//! What the form controls share as members of a form: reporting a change,
//! following a form reset, and showing their validity. In Web Awesome this is
//! the `WebAwesomeFormAssociatedElement` base class and `ElementInternals`;
//! here a control is plain markup around native fields, the state lives in the
//! DOM, and one set of document-level listeners serves every control.
//!
//! - **Value.** A control keeps what it submits in native fields: a visible one, or hidden ones it writes to
//!   ([`sync_hidden_values`]).
//! - **Change.** [`notify_change`] reports a change made by the user the way a native field does.
//! - **Reset.** A control registers what brings it back to its initial state with [`on_reset`]. The browser has reset
//!   its visible native fields by then, so the control reads them back; a hidden input has no initial value of its own,
//!   and keeps the one it was rendered with aside.
//! - **Validity.** The browser validates the native fields. [`set_error`] adds a custom error to a control, and the
//!   `user-invalid`/`user-valid` classes follow the validity of a control once the user has dealt with it, for a
//!   stylesheet to show it — the `:state(user-invalid)` of Web Awesome.

use std::cell::RefCell;

use const_format::concatcp;
use js_sys::{Function, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::access::CastToElement;
use web_sys::{AddEventListenerOptions, Element, Event};
use wingy_hypertext::class::{CHECKBOX, FORM_CONTROL, RADIO, RATING, SWITCH, USER_INVALID, USER_VALID};

use crate::util::event;

/// A form control: the element the validity classes are put on.
const CONTROL_SELECTOR: &str = concatcp!(
    '.',
    FORM_CONTROL,
    ", .",
    RATING,
    ", .",
    CHECKBOX,
    ", .",
    SWITCH,
    ", .",
    RADIO
);

/// The native fields of a control the browser validates. A hidden input and
/// a readonly one are barred from validation, so they are not among them.
const FIELD_SELECTOR: &str = "input:not([type='hidden'], [readonly]), textarea:not([readonly]), select";

/// What reads a custom error out: the element of a control that takes the
/// focus, where it is not the validated field itself.
const WIDGET_SELECTOR: &str = "[role='combobox'], [role='slider']";

/// Set on a control the user has dealt with: changed it, left it, or tried to
/// submit its form. Its validity is shown from then on — a form is not marked
/// invalid before anyone has touched it.
const INTERACTED: &str = "data-interacted";

type ResetHandler = Box<dyn Fn(&Element)>;

thread_local! {
    static RESET_HANDLERS: RefCell<Vec<(String, ResetHandler)>> = const { RefCell::new(Vec::new()) };
}

//
// Change
//

/// Reports a change of a control made by the user with bubbling `input` and
/// `change` events, as a native field does.
pub fn notify_input_change(control: &Element) {
    event::dispatch(control, event::INPUT, true).ok();
    event::dispatch(control, event::CHANGE, true).ok();
}

//
// Value
//

/// The value a hidden input was rendered with, kept on it once the client
/// writes another: the `value` of a hidden input is its `value` attribute, so
/// unlike a visible field it has nothing a form reset could bring it back to.
const DEFAULT_VALUE: &str = "data-default-value";

/// Marks a hidden input added by the client: one that is not there initially.
const ADDED: &str = "data-added";

/// Writes the value a control submits into one of its hidden inputs, keeping
/// the value it was rendered with for a reset.
pub fn set_hidden_value(input: &Element, value: &str) {
    if !input.has_attribute(DEFAULT_VALUE) {
        let rendered = input.get_attribute("value").unwrap_or_default();
        input.set_attribute(DEFAULT_VALUE, &rendered).ok();
    }
    input.set_attribute("value", value).ok();
}

/// The value a hidden input was rendered with: what a reset brings its control
/// back to.
pub fn default_hidden_value(input: &Element) -> String {
    input
        .get_attribute(DEFAULT_VALUE)
        .or_else(|| input.get_attribute("value"))
        .unwrap_or_default()
}

fn hidden_inputs(container: &Element) -> impl Iterator<Item = Element> {
    dom::existing::select_all_elements_from(container, ":scope > input[type='hidden']")
}

/// Makes the hidden inputs of `container` submit `values` under `name`, one
/// input per value: for a control with a list of values.
pub fn sync_hidden_values(container: &Element, name: &str, values: &[String]) -> Option<()> {
    let inputs: Vec<Element> = hidden_inputs(container).collect();

    for (index, value) in values.iter().enumerate() {
        let input = match inputs.get(index) {
            Some(input) => input.clone(),
            None => {
                let input = dom::existing::document().create_element("input").ok()?;
                input.set_attribute("type", "hidden").ok()?;
                input.set_attribute(ADDED, "").ok()?;
                container.append_child(&input).ok()?;
                input
            },
        };
        input.set_attribute("name", name).ok()?;
        set_hidden_value(&input, value);
        input.remove_attribute("disabled").ok();
    }

    // The inputs the control was rendered with stay for a reset to find its
    // initial values in; disabled, they submit nothing. The added ones go.
    for input in inputs.iter().skip(values.len()) {
        if input.has_attribute(ADDED) {
            input.remove();
        } else {
            set_hidden_value(input, "");
            input.set_attribute("disabled", "").ok();
        }
    }

    Some(())
}

/// The values the hidden inputs of `container` submit.
pub fn hidden_values(container: &Element) -> Vec<String> {
    hidden_inputs(container)
        .filter(|input| !input.has_attribute("disabled"))
        .map(|input| input.get_attribute("value").unwrap_or_default())
        .collect()
}

/// The values the hidden inputs of `container` were rendered with: what a
/// reset brings a control with a list of values back to.
pub fn default_hidden_values(container: &Element) -> Vec<String> {
    hidden_inputs(container)
        .filter(|input| !input.has_attribute(ADDED))
        .map(|input| default_hidden_value(&input))
        .collect()
}

//
// Reset
//

/// The form a native field belongs to: the one it is in, or the one its `form`
/// attribute names.
fn form_of(field: &Element) -> Option<JsValue> {
    Reflect::get(field, &"form".into())
        .ok()
        .filter(|form| !form.is_null() && !form.is_undefined())
}

/// Whether a control belongs to `form`: one of its native fields does.
fn belongs_to(control: &Element, form: &Element) -> bool {
    let form = JsValue::from(form.clone());
    dom::existing::select_all_elements_from(control, "input, textarea, select")
        .any(|field| form_of(&field).is_some_and(|owner| owner == form))
}

/// Registers what brings the controls matching `selector` back to their
/// initial state when their form is reset. The handler runs once the browser
/// has reset the native fields of the form, so their values are the initial
/// ones again: the control reads them back.
pub fn on_reset(selector: &str, handler: impl Fn(&Element) + 'static) {
    RESET_HANDLERS.with_borrow_mut(|handlers| handlers.push((selector.to_string(), Box::new(handler))));
}

/// The reset happens after its event has been dispatched, and not at all when
/// a listener cancels it: the controls follow a moment later.
fn handle_reset(event: &Event) -> Option<()> {
    let form = event.target()?.maybe_into_element()?;
    let event = event.clone();

    dom::set_timeout(
        move || {
            if event.default_prevented() {
                return;
            }

            RESET_HANDLERS.with_borrow(|handlers| {
                for (selector, handler) in handlers {
                    for control in dom::existing::select_all_elements(selector) {
                        if belongs_to(&control, &form) {
                            handler(&control);
                        }
                    }
                }
            });

            // A form that has been reset has not been dealt with yet
            for control in dom::existing::select_all_elements(CONTROL_SELECTOR) {
                if belongs_to(&control, &form) {
                    control.remove_attribute(INTERACTED).ok();
                    update_validity(&control);
                }
            }
        },
        0,
    )
    .ok()?;

    Some(())
}

//
// Validity
//

fn fields(control: &Element) -> impl Iterator<Item = Element> {
    dom::existing::select_all_elements_from(control, FIELD_SELECTOR)
}

fn is_field_valid(field: &Element) -> bool {
    Reflect::get(field, &"validity".into())
        .and_then(|validity| Reflect::get(&validity, &"valid".into()))
        .ok()
        .and_then(|valid| valid.as_bool())
        .unwrap_or(true)
}

/// Whether every native field of the control satisfies its constraints.
pub fn is_valid(control: &Element) -> bool {
    fields(control).all(|field| is_field_valid(&field))
}

/// Puts the validity of a control the user has dealt with on it, as the
/// `user-invalid` or the `user-valid` class; a control not dealt with yet
/// carries neither.
pub fn update_validity(control: &Element) {
    let interacted = control.has_attribute(INTERACTED);
    let valid = is_valid(control);
    let classes = control.class_list();

    classes.toggle_with_force(USER_INVALID, interacted && !valid).ok();
    classes.toggle_with_force(USER_VALID, interacted && valid).ok();
}

/// Sets a custom error on a control, or clears it with `None`. The message is
/// what the browser shows when the form is submitted or the control is asked
/// to report its validity; while it is set the control is invalid, whatever
/// its value. For the errors the browser can't tell itself: a constraint of
/// the component, an answer of the server.
///
/// The error is kept by the first native field of the control. A control with
/// hidden inputs only has none to keep it, and is not validated by the browser.
pub fn set_error(control: &Element, message: Option<&str>) -> Option<()> {
    let field = fields(control).next()?;
    let set_custom_validity: Function = Reflect::get(&field, &"setCustomValidity".into())
        .ok()?
        .dyn_into()
        .ok()?;
    set_custom_validity
        .call1(&field, &JsValue::from_str(message.unwrap_or_default()))
        .ok()?;

    for widget in dom::existing::select_all_elements_from(control, WIDGET_SELECTOR) {
        match message {
            Some(_) => widget.set_attribute("aria-invalid", "true").ok(),
            None => widget.remove_attribute("aria-invalid").ok(),
        };
    }

    update_validity(control);

    Some(())
}

/// Marks the controls `field` is in as dealt with, and shows their validity.
/// A field is in several controls at once when it is in a group: the radio and
/// its radio group.
fn mark_interacted(field: &Element) {
    let mut control = field.closest(CONTROL_SELECTOR).ok().flatten();
    while let Some(element) = control {
        element.set_attribute(INTERACTED, "").ok();
        update_validity(&element);
        control = element
            .parent_element()
            .and_then(|parent| parent.closest(CONTROL_SELECTOR).ok().flatten());
    }
}

fn handle_interaction(event: &Event) -> Option<()> {
    mark_interacted(&event.target()?.maybe_into_element()?);
    Some(())
}

fn handle_input(event: &Event) -> Option<()> {
    let mut control = event.target()?.maybe_into_element()?.closest(CONTROL_SELECTOR).ok()?;
    while let Some(element) = control {
        if element.has_attribute(INTERACTED) {
            update_validity(&element);
        }
        control = element
            .parent_element()
            .and_then(|parent| parent.closest(CONTROL_SELECTOR).ok().flatten());
    }
    Some(())
}

/// Installs the document-level listeners the form controls share: the reset of
/// a form, and the validity classes. Call it once, next to the `listen_*` of
/// the controls.
pub fn listen_forms() {
    let document = dom::existing::document();

    document.add_steady_event_listener("reset", |event| {
        handle_reset(&event);
    });

    // The user has changed a control, or left it
    for event_type in ["change", "focusout"] {
        document.add_steady_event_listener(event_type, |event| {
            handle_interaction(&event);
        });
    }
    // The validity of a control already dealt with follows what is typed
    document.add_steady_event_listener("input", |event| {
        handle_input(&event);
    });

    // Or has tried to submit the form. `invalid` doesn't bubble, but it does
    // capture.
    let capture = AddEventListenerOptions::new();
    capture.set_capture(true);
    document.add_steady_event_listener_with_options(
        "invalid",
        |event| {
            handle_interaction(&event);
        },
        &capture,
    );
}
