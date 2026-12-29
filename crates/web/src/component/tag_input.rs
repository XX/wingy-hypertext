//! A `TagInput` behavior: turning typed and pasted text into tags, removing
//! them, moving along them with the keyboard, the limits and the validity.
//! The tags are the state: each `.tag` of the list carries its value, and the
//! hidden inputs the form submits follow them (`util::form`).
//!
//! Nothing is said to screen readers from here: what has happened is reported
//! with events, and `util::announce` (or the application) puts it into words.

use const_format::concatcp;
use hypertext::RenderableExt;
use js_sys::{Array, Function, Object, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::JsObjectAccess;
use wasm_dom::existing::access::{CastToElement, CastToHtmlElement};
use web_sys::{AddEventListenerOptions, Element, Event, HtmlInputElement, KeyboardEvent};
use wingy_hypertext::attributes::CommonAttributeSetters;
use wingy_hypertext::attrs;
use wingy_hypertext::class::{
    BLANK, CLEAR_BUTTON, CONTROL, DISABLED, END, HAS_TAGS, PILL, READONLY, START, TAG, TAG_INPUT, TAG_INPUT_BOX,
    TAG_INPUT_VALIDITY, TAG_INPUT_VALUES, TAG_REMOVE, TAGS,
};
use wingy_hypertext::component::tag::Tag;
use wingy_hypertext::component::tag_input::split_tags;

use crate::util::direction::is_rtl;
use crate::util::focus::focus_without_scroll;
use crate::util::{event, form};

pub const REASON_TOO_FEW: &str = "too-few";
pub const REASON_TOO_MANY: &str = "too-many";

const ROOT_SELECTOR: &str = concatcp!('.', TAG_INPUT);
const BOX_SELECTOR: &str = concatcp!('.', TAG_INPUT_BOX);
const CONTROL_SELECTOR: &str = concatcp!(BOX_SELECTOR, " > .", CONTROL);
const TAG_SELECTOR: &str = concatcp!(ROOT_SELECTOR, " .", TAGS, " > .", TAG);
const REMOVE_SELECTOR: &str = concatcp!(TAG_SELECTOR, " .", TAG_REMOVE);
const CLEAR_SELECTOR: &str = concatcp!(BOX_SELECTOR, " > .", CLEAR_BUTTON);
const DECORATION_SELECTOR: &str = concatcp!(BOX_SELECTOR, " > .", START, ", ", BOX_SELECTOR, " > .", END);

/// Set on the tag a refused duplicate repeats, for a moment.
const SHAKE: &str = "shake";
const SHAKE_MS: i32 = 300;

struct Config {
    delimiter: String,
    max: Option<usize>,
    min: Option<usize>,
    allow_duplicates: bool,
    locked: bool,
}

fn config(root: &Element) -> Config {
    let number = |name| root.get_attribute(name).and_then(|value| value.parse().ok());
    let classes = root.class_list();

    Config {
        delimiter: root.get_attribute("data-delimiter").unwrap_or_default(),
        max: number("data-max-tags"),
        min: number("data-min-tags"),
        allow_duplicates: root.has_attribute("data-allow-duplicates"),
        locked: classes.contains(DISABLED) || classes.contains(READONLY),
    }
}

fn part(root: &Element, class: &str) -> Option<Element> {
    root.query_selector(&format!(".{class}")).ok()?
}

fn control(root: &Element) -> Option<HtmlInputElement> {
    root.query_selector(CONTROL_SELECTOR).ok()??.dyn_into().ok()
}

fn tags(root: &Element) -> Vec<Element> {
    part(root, TAGS)
        .map(|list| dom::existing::select_all_elements_from(&list, concatcp!(":scope > .", TAG)).collect())
        .unwrap_or_default()
}

fn values(root: &Element) -> Vec<String> {
    tags(root)
        .iter()
        .map(|tag| tag.get_attribute("data-value").unwrap_or_default())
        .collect()
}

fn root_of(element: &Element) -> Option<Element> {
    element.closest(ROOT_SELECTOR).ok()?
}

//
// State
//

fn create_tag(root: &Element, value: &str) -> Option<Element> {
    let classes = root.class_list();
    let remove_label = root.get_attribute("data-remove-label");
    let mut tag = Tag::builder()
        .pill(classes.contains(PILL))
        .with_remove(!classes.contains(READONLY))
        .attrs(attrs!["role" = &"listitem", "tabindex" = &"-1"])
        .children(&value);
    if let Some(label) = &remove_label {
        tag = tag.remove_label(label.as_str());
    }

    let holder = dom::existing::document().create_element("div").ok()?;
    holder.set_inner_html(tag.render().as_inner());
    let tag = holder.first_element_child()?;
    tag.set_attribute("data-value", value).ok()?;
    Some(tag)
}

/// Makes the tags of the control the given ones: the list, the hidden inputs
/// the form submits, and everything that follows from their number.
fn apply(root: &Element, values: &[String]) -> Option<()> {
    let list = part(root, TAGS)?;
    list.set_inner_html("");
    for value in values {
        let tag = create_tag(root, value)?;
        list.append_child(&tag).ok()?;
    }

    let hidden = part(root, TAG_INPUT_VALUES)?;
    let name = hidden.get_attribute("data-name").unwrap_or_default();
    form::sync_hidden_values(&hidden, &name, values);
    if root.class_list().contains(DISABLED) {
        // A disabled control submits nothing
        for input in dom::existing::select_all_elements_from(&hidden, "input") {
            input.set_attribute("disabled", "").ok();
        }
    }

    refresh(root)
}

/// Brings what depends on the number of the tags in line with it.
fn refresh(root: &Element) -> Option<()> {
    let config = config(root);
    let count = tags(root).len();
    let at_max = config.max.is_some_and(|max| count >= max);

    root.class_list().toggle_with_force(BLANK, count == 0).ok();
    part(root, TAG_INPUT_BOX)?
        .class_list()
        .toggle_with_force(HAS_TAGS, count > 0)
        .ok();

    // No more tags fit: the text box takes no text, and promises none
    let control = control(root)?;
    control.set_read_only(root.class_list().contains(READONLY) || at_max);
    match root.get_attribute("data-placeholder").filter(|_| !at_max) {
        Some(placeholder) => control.set_placeholder(&placeholder),
        None => control.set_placeholder(""),
    }

    if let Some(clear) = part(root, CLEAR_BUTTON) {
        if count == 0 || config.locked {
            clear.set_attribute("hidden", "").ok();
        } else {
            clear.remove_attribute("hidden").ok();
        }
    }

    // The validity anchor is empty without tags, so `required` is native
    if let Some(anchor) = part(root, TAG_INPUT_VALIDITY).and_then(|anchor| anchor.dyn_into::<HtmlInputElement>().ok()) {
        anchor.set_value(if count > 0 { "1" } else { "" });
    }

    // The limits are not something a browser knows of: whoever listens puts
    // the error into words and sets it (`form::set_error`). No tags at all is
    // not too few, as an empty field is not too short.
    let reason = match (config.min, config.max) {
        (Some(min), _) if count > 0 && count < min => Some(REASON_TOO_FEW),
        (_, Some(max)) if count > max => Some(REASON_TOO_MANY),
        _ => None,
    };
    form::set_error(root, None);
    let detail = Object::new();
    detail.set("reason", reason.map_or(JsValue::NULL, JsValue::from));
    detail.set("count", count as u32);
    detail.set("min", config.min.map_or(JsValue::NULL, |min| JsValue::from(min as u32)));
    detail.set("max", config.max.map_or(JsValue::NULL, |max| JsValue::from(max as u32)));
    event::dispatch_custom(root, event::TAGS_VALIDITY, true, false, detail.as_ref()).ok();

    Some(())
}

//
// Adding and removing
//

fn shake(tag: &Element) {
    tag.class_list().add_1(SHAKE).ok();
    let tag = tag.clone();
    dom::set_timeout(
        move || {
            tag.class_list().remove_1(SHAKE).ok();
        },
        SHAKE_MS,
    )
    .ok();
}

fn report(root: &Element, event_type: &str, name: &str, value: impl Into<JsValue>) {
    let detail = Object::new();
    Reflect::set(&detail, &name.into(), &value.into()).ok();
    event::dispatch_custom(root, event_type, true, true, detail.as_ref()).ok();
}

/// Whether `text` may become a tag next to `current`: trimmed and not empty,
/// within the limit, not a duplicate, and not refused by a `wg-create` listener.
fn accepts(root: &Element, config: &Config, current: &[String], text: &str) -> bool {
    let tag = text.trim();
    if config.locked || tag.is_empty() || config.max.is_some_and(|max| current.len() >= max) {
        return false;
    }

    if !config.allow_duplicates
        && let Some(index) = current.iter().position(|value| value == tag)
    {
        // The shake is for the eye only
        if let Some(existing) = tags(root).get(index) {
            shake(existing);
        }
        report(root, event::DUPLICATE_TAG, "value", tag);
        return false;
    }

    let detail = Object::new();
    detail.set("inputValue", tag);
    event::dispatch_custom(root, event::CREATE, true, true, detail.as_ref()).unwrap_or(true)
}

/// Adds every text that passes the rules as a tag, and reports the change
/// once. Returns the texts that were refused, for the caller to put back into
/// the text box instead of losing them.
fn add_tags<'t>(root: &Element, texts: impl IntoIterator<Item = &'t str>) -> Vec<String> {
    let config = config(root);
    let mut current = values(root);
    let before = current.len();
    let mut rejected = Vec::new();

    for text in texts {
        if accepts(root, &config, &current, text) {
            current.push(text.trim().to_string());
        } else if !text.trim().is_empty() {
            rejected.push(text.trim().to_string());
        }
    }

    if current.len() > before {
        apply(root, &current);
        form::notify_input_change(root);
        let added: Array = current[before..]
            .iter()
            .map(|tag| JsValue::from(tag.as_str()))
            .collect();
        report(root, event::ADD_TAGS, "values", added);
    }

    rejected
}

/// Removes the tag at `index` on behalf of the user.
fn remove_at(root: &Element, index: usize) -> bool {
    let mut current = values(root);
    if config(root).locked || index >= current.len() {
        return false;
    }

    let removed = current.remove(index);
    apply(root, &current);
    form::notify_input_change(root);
    report(root, event::REMOVE_TAG, "value", removed);
    true
}

fn clear(root: &Element) {
    if config(root).locked || values(root).is_empty() {
        return;
    }
    apply(root, &[]);
    if let Some(control) = control(root) {
        control.set_value("");
    }
    form::notify_input_change(root);
    event::dispatch_custom(root, event::CLEAR, true, true, &JsValue::NULL).ok();
}

//
// Focus
//

fn focus_tag(root: &Element, index: usize) {
    if let Some(tag) = tags(root).get(index).and_then(|tag| tag.maybe_as_html()) {
        focus_without_scroll(tag);
    }
}

fn focus_control(root: &Element) {
    if let Some(control) = control(root) {
        focus_without_scroll(&control);
    }
}

//
// Event handlers
//

fn is_composing(event: &Event) -> bool {
    Reflect::get(event, &"isComposing".into()).is_ok_and(|composing| composing.is_truthy())
}

fn first_delimiter(config: &Config) -> String {
    config.delimiter.chars().next().map(String::from).unwrap_or_default()
}

/// The text box of the tag input the event is on.
fn control_of(event: &Event) -> Option<(Element, HtmlInputElement)> {
    let target = event.target()?.maybe_into_element()?;
    if !target.matches(CONTROL_SELECTOR).unwrap_or(false) {
        return None;
    }
    Some((root_of(&target)?, target.dyn_into().ok()?))
}

/// A delimiter typed into the text box turns what precedes it into tags.
fn handle_input(event: &Event) -> Option<()> {
    let (root, control) = control_of(event)?;
    let config = config(&root);
    let text = control.value();

    // An IME composition is not split until it is done
    if config.delimiter.is_empty() || is_composing(event) || !text.contains(|ch| config.delimiter.contains(ch)) {
        return None;
    }

    let mut segments: Vec<&str> = text.split(|ch| config.delimiter.contains(ch)).collect();
    let remainder = segments.pop().unwrap_or_default().to_string();
    let mut kept = add_tags(&root, segments);
    if !remainder.is_empty() {
        kept.push(remainder);
    }
    control.set_value(&kept.join(&first_delimiter(&config)));

    Some(())
}

/// Pasted text with delimiters in it becomes tags at once.
fn handle_paste(event: &Event) -> Option<()> {
    let (root, control) = control_of(event)?;
    let config = config(&root);
    if config.locked || config.delimiter.is_empty() {
        return None;
    }

    let data = Reflect::get(event, &"clipboardData".into()).ok()?;
    let get_data: Function = Reflect::get(&data, &"getData".into()).ok()?.dyn_into().ok()?;
    let pasted = get_data.call1(&data, &"text/plain".into()).ok()?.as_string()?;
    // Text without a delimiter is inserted by the browser as usual
    if !pasted.contains(|ch| config.delimiter.contains(ch)) {
        return None;
    }
    event.prevent_default();

    let value = control.value();
    let chars: Vec<char> = value.chars().collect();
    let start = control
        .selection_start()
        .ok()
        .flatten()
        .map_or(chars.len(), |at| at as usize);
    let end = control.selection_end().ok().flatten().map_or(start, |at| at as usize);
    let combined: String = chars[..start.min(chars.len())]
        .iter()
        .copied()
        .chain(pasted.chars())
        .chain(chars[end.clamp(start, chars.len()).min(chars.len())..].iter().copied())
        .collect();

    let rejected = add_tags(&root, split_tags(&combined, &config.delimiter));
    control.set_value(&rejected.join(&first_delimiter(&config)));

    Some(())
}

fn submit_form(control: &HtmlInputElement) -> Option<()> {
    let form = control.form()?;
    let request_submit: Function = Reflect::get(&form, &"requestSubmit".into()).ok()?.dyn_into().ok()?;
    request_submit.call0(&form).ok().map(drop)
}

fn handle_control_keydown(event: &Event) -> Option<()> {
    let keyboard: &KeyboardEvent = event.dyn_ref()?;
    let (root, control) = control_of(event)?;
    if keyboard.is_composing() {
        return None;
    }

    let config = config(&root);
    let text = control.value();
    let modifier = keyboard.meta_key() || keyboard.ctrl_key() || keyboard.shift_key() || keyboard.alt_key();
    let previous_key = if is_rtl(&root) { "ArrowRight" } else { "ArrowLeft" };
    let count = tags(&root).len();

    match keyboard.key().as_str() {
        // With text it adds a tag; without, it submits the form, as in a native input
        "Enter" if !modifier => {
            if text.is_empty() {
                submit_form(&control);
            } else {
                event.prevent_default();
                if add_tags(&root, [text.as_str()]).is_empty() {
                    control.set_value("");
                }
            }
        },
        // A text box that is not editable: WebKit takes an unhandled
        // Backspace there for the gesture of going back
        "Backspace" if config.locked => event.prevent_default(),
        _ if config.locked => {},
        "Backspace" if text.is_empty() && count > 0 => {
            event.prevent_default();
            remove_at(&root, count - 1);
        },
        key if key == previous_key
            && !modifier
            && text.is_empty()
            && count > 0
            && control.selection_start().ok().flatten() == Some(0) =>
        {
            event.prevent_default();
            focus_tag(&root, count - 1);
        },
        "Escape" if !text.is_empty() => {
            event.prevent_default();
            control.set_value("");
            event::dispatch(&root, event::INPUT, true).ok();
        },
        _ => {},
    }

    Some(())
}

fn handle_tag_keydown(event: &Event) -> Option<()> {
    let keyboard: &KeyboardEvent = event.dyn_ref()?;
    let target = event.target()?.maybe_into_element()?;
    let tag = target.closest(TAG_SELECTOR).ok()??;
    let root = root_of(&tag)?;
    let key = keyboard.key();

    // A focused tag is not editable either: see the Backspace above
    if key == "Backspace" || key == "Delete" {
        event.prevent_default();
    }
    if config(&root).locked {
        return None;
    }

    let all = tags(&root);
    let index = all.iter().position(|other| other.is_same_node(Some(&tag)))?;
    let last = all.len() - 1;
    let (previous_key, next_key) = if is_rtl(&root) {
        ("ArrowRight", "ArrowLeft")
    } else {
        ("ArrowLeft", "ArrowRight")
    };

    match key.as_str() {
        key if key == previous_key => {
            event.prevent_default();
            focus_tag(&root, index.saturating_sub(1));
        },
        key if key == next_key => {
            event.prevent_default();
            if index < last {
                focus_tag(&root, index + 1);
            } else {
                focus_control(&root);
            }
        },
        "Home" => {
            event.prevent_default();
            focus_tag(&root, 0);
        },
        "End" => {
            event.prevent_default();
            focus_control(&root);
        },
        "Backspace" => {
            remove_at(&root, index);
            if index > 0 {
                focus_tag(&root, index - 1);
            } else {
                focus_control(&root);
            }
        },
        "Delete" => {
            remove_at(&root, index);
            if index < last {
                focus_tag(&root, index);
            } else if index > 0 {
                focus_tag(&root, index - 1);
            } else {
                focus_control(&root);
            }
        },
        "Escape" => focus_control(&root),
        // A printable key goes back to the text box, so the typing goes on
        key if key.chars().count() == 1 && !(keyboard.meta_key() || keyboard.ctrl_key() || keyboard.alt_key()) => {
            focus_control(&root);
        },
        _ => {},
    }

    Some(())
}

/// Text left in the text box becomes a tag when the focus leaves it, so a
/// draft never lingers; what is refused is dropped for the same reason.
fn handle_focusout(event: &Event) -> Option<()> {
    let (root, control) = control_of(event)?;
    let text = control.value();
    if !text.is_empty() && !config(&root).locked {
        add_tags(&root, [text.as_str()]);
        control.set_value("");
    }
    Some(())
}

/// A press on the box, its tags or its buttons keeps the focus in the text
/// box: losing it would turn the draft into a tag.
fn handle_mousedown(event: &Event) -> Option<()> {
    let target = event.target()?.maybe_into_element()?;
    target.closest(BOX_SELECTOR).ok()??;
    if target.matches(CONTROL_SELECTOR).unwrap_or(false) || target.closest(DECORATION_SELECTOR).ok()?.is_some() {
        return None;
    }
    event.prevent_default();
    Some(())
}

fn handle_click(event: &Event) -> Option<()> {
    let target = event.target()?.maybe_into_element()?;
    let root = root_of(&target)?;
    if root.class_list().contains(DISABLED) {
        return None;
    }

    if let Some(button) = target.closest(REMOVE_SELECTOR).ok().flatten() {
        // The tag would ask to be removed with `wg-remove`, for whoever
        // listens to take it out of the page past the control: the control
        // removes its tags itself, and the request goes no further
        event.stop_propagation();
        let tag = button.closest(TAG_SELECTOR).ok()??;
        let index = tags(&root).iter().position(|other| other.is_same_node(Some(&tag)))?;
        if remove_at(&root, index) {
            focus_control(&root);
        }
    } else if target.closest(CLEAR_SELECTOR).ok()?.is_some() {
        clear(&root);
        focus_control(&root);
    } else if let Some(tag) = target.closest(TAG_SELECTOR).ok().flatten() {
        focus_without_scroll(tag.maybe_as_html()?);
    } else if target.closest(BOX_SELECTOR).ok()?.is_some()
        && !target.matches(CONTROL_SELECTOR).unwrap_or(false)
        && target.closest(DECORATION_SELECTOR).ok()?.is_none()
    {
        focus_control(&root);
    }

    Some(())
}

/// Brings a tag input of a reset form back to the tags it was rendered with.
/// A reset is not a change made by the user, so it is not reported.
fn reset_tag_input(root: &Element) {
    if let Some(hidden) = part(root, TAG_INPUT_VALUES) {
        apply(root, &form::default_hidden_values(&hidden));
    }
    if let Some(control) = control(root) {
        control.set_value("");
    }
}

//
// Initialization
//

/// Synchronizes every tag input on the page with its markup. Run it after
/// every render.
pub fn init_tag_inputs() {
    for root in dom::existing::select_all_elements(ROOT_SELECTOR) {
        refresh(&root);
    }
}

/// Installs the document-level listeners that drive all tag inputs on the page.
pub fn listen_tag_inputs() {
    let document = dom::existing::document();

    form::on_reset(ROOT_SELECTOR, reset_tag_input);

    document.add_steady_event_listener("input", |event| {
        handle_input(&event);
    });
    document.add_steady_event_listener("paste", |event| {
        handle_paste(&event);
    });
    document.add_steady_event_listener("keydown", |event| {
        handle_control_keydown(&event).or_else(|| handle_tag_keydown(&event));
    });
    document.add_steady_event_listener("focusout", |event| {
        handle_focusout(&event);
    });
    document.add_steady_event_listener("mousedown", |event| {
        handle_mousedown(&event);
    });

    // Before the listeners of the page: the click on the remove button of a
    // tag is the control's own, see `handle_click`
    let capture = AddEventListenerOptions::new();
    capture.set_capture(true);
    document.add_steady_event_listener_with_options(
        "click",
        |event| {
            handle_click(&event);
        },
        &capture,
    );
}
