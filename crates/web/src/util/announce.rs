//! Announcements for screen readers: a change that only the eye can see — an
//! icon that turns into a check mark, a file that leaves a list — is told to
//! assistive devices through a live region.
//!
//! The components don't announce anything themselves: they report what has
//! happened with events (`util::event`), and what is said of it is up to the
//! application — it knows the language and what is worth saying. It listens
//! to the events and calls [`announce`]. [`listen_announcements`] is that
//! listener ready-made, in English: an application that has nothing to add
//! installs it next to the other `listen_*`, and one that speaks for itself
//! leaves it out, or cancels the events it answers (`preventDefault()`).
//!
//! There is one visually hidden region per politeness in `<body>`, created on
//! the first announcement and found by its attribute afterwards, so a region
//! that came back with a page restored from the history is used again rather
//! than doubled. Each announcement is a node of its own, so the same message
//! said twice is announced twice, and is removed a while later, so stale text
//! is not read again when the focus comes by.

use std::borrow::Cow;

use js_sys::{Array, Date, Reflect};
use wasm_bindgen::JsCast;
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::access::CastToElement;
use web_sys::{Element, Event};
use wingy_hypertext::class::{TAG_INPUT, VISUALLY_HIDDEN_FORCE};

use crate::component::select;
use crate::component::tag_input::{REASON_TOO_FEW, REASON_TOO_MANY};
use crate::util::{event, form};

/// Marks a live region, with its politeness as the value.
const REGION_ATTR: &str = "data-wg-live";

/// The time a message was announced at, on its node.
const TIME_ATTR: &str = "data-at";

/// How long a message stays in the region, in milliseconds.
const CLEAR_DELAY: i32 = 7_000;

/// Whether an announcement waits for the screen reader to finish what it is
/// saying, or interrupts it.
#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum Politeness {
    Polite,
    Assertive,
}

impl Politeness {
    const fn as_str(self) -> &'static str {
        match self {
            Self::Polite => "polite",
            Self::Assertive => "assertive",
        }
    }
}

fn region(politeness: Politeness) -> Option<Element> {
    let document = dom::existing::document();
    let body = document.body()?;
    let selector = format!(":scope > [{REGION_ATTR}='{}']", politeness.as_str());

    if let Some(region) = body.query_selector(&selector).ok().flatten() {
        return Some(region);
    }

    let region = document.create_element("div").ok()?;
    region.set_attribute(REGION_ATTR, politeness.as_str()).ok()?;
    region.set_attribute("role", "log").ok()?;
    region.set_attribute("aria-live", politeness.as_str()).ok()?;
    region.set_attribute("aria-relevant", "additions").ok()?;
    // Hidden from the eye only: `hidden` or `display: none` would take it out
    // of the accessibility tree
    region.class_list().add_1(VISUALLY_HIDDEN_FORCE).ok()?;
    body.append_child(&region).ok()?;

    Some(region)
}

/// Drops the messages that have outlived their time: the ones of a region
/// restored from the history have no timer left to remove them.
fn drop_stale(region: &Element, now: f64) {
    let mut node = region.first_element_child();
    while let Some(message) = node {
        node = message.next_element_sibling();
        let at = message
            .get_attribute(TIME_ATTR)
            .and_then(|at| at.parse::<f64>().ok())
            .unwrap_or(0.0);
        if now - at >= f64::from(CLEAR_DELAY) {
            message.remove();
        }
    }
}

/// Announces `message` politely: after what the screen reader is saying now.
/// An empty message is ignored.
pub fn announce(message: &str) {
    announce_with(message, Politeness::Polite);
}

/// Announces `message` with the given politeness.
pub fn announce_with(message: &str, politeness: Politeness) -> Option<()> {
    if message.is_empty() {
        return None;
    }

    let region = region(politeness)?;
    let now = Date::now();
    drop_stale(&region, now);

    let node = dom::existing::document().create_element("div").ok()?;
    node.set_attribute(TIME_ATTR, &now.to_string()).ok()?;
    node.set_text_content(Some(message));
    region.append_child(&node).ok()?;

    dom::set_timeout(move || node.remove(), CLEAR_DELAY).ok()?;

    Some(())
}

//
// The default announcements
//

pub fn detail_string(event: &Event, name: &str) -> Option<String> {
    let detail = Reflect::get(event, &"detail".into()).ok()?;
    Reflect::get(&detail, &name.into()).ok()?.as_string()
}

/// What the default listener says of an event, in English.
fn default_event_message(event: &Event) -> Option<Cow<'static, str>> {
    let message = match event.type_().as_str() {
        event::COPY => Cow::Borrowed("Copied"),
        event::COPY_ERROR => Cow::Borrowed("Error"),
        event::CLEAR if is_tag_input(event) => Cow::Borrowed("All tags removed"),
        event::CLEAR => Cow::Borrowed("Selection cleared"),
        event::REMOVE_TAG => removed_message(&detail_string(event, "value")?).into(),
        event::DUPLICATE_TAG => format!("{} is already added", detail_string(event, "value")?).into(),
        event::ADD_TAGS => {
            let detail = Reflect::get(event, &"detail".into()).ok()?;
            let values: Array = Reflect::get(&detail, &"values".into()).ok()?.dyn_into().ok()?;
            match values.length() {
                0 => return None,
                1 => format!("{} added", values.get(0).as_string()?).into(),
                count => format!("{count} tags added").into(),
            }
        },
        event::DESELECT => removed_message(&detail_string(event, "label")?).into(),
        event::REMOVE_FILE => removed_message(&detail_string(event, "name")?).into(),
        event::ADD_FILES => {
            let detail = Reflect::get(event, &"detail".into()).ok()?;
            let names: Array = Reflect::get(&detail, &"names".into()).ok()?.dyn_into().ok()?;
            let names: Vec<String> = names.iter().filter_map(|name| name.as_string()).collect();
            added_message(&names)?.into()
        },
        _ => return None,
    };

    Some(message)
}

fn is_tag_input(event: &Event) -> bool {
    event
        .target()
        .and_then(|target| target.maybe_into_element())
        .is_some_and(|target| target.class_list().contains(TAG_INPUT))
}

/// What a `multiple` select says of its selection.
fn selection_text(count: usize) -> Cow<'static, str> {
    match count {
        0 => Cow::Borrowed(""),
        1 => Cow::Borrowed("1 option selected"),
        count => format!("{count} options selected").into(),
    }
}

fn removed_message(name: &str) -> String {
    format!("{name} removed")
}

fn added_message(names: &[String]) -> Option<String> {
    match names {
        [] => None,
        [name] => Some(format!("{name} added")),
        names => Some(format!("{} files added", names.len())),
    }
}

pub fn describe_selection<'a>(event: &Event, selection_text: impl Fn(usize) -> Cow<'a, str>) -> Option<()> {
    let select = event.target()?.maybe_into_element()?;
    let detail = Reflect::get(event, &"detail".into()).ok()?;
    let count = Reflect::get(&detail, &"count".into()).ok()?.as_f64()?;
    select::set_display_text(&select, &selection_text(count as _));
    Some(())
}

fn tags_error(reason: &str, limit: u32) -> Option<Cow<'static, str>> {
    let tags = if limit == 1 { "tag" } else { "tags" };
    match reason {
        REASON_TOO_FEW => Some(format!("Add at least {limit} {tags}").into()),
        REASON_TOO_MANY => Some(format!("Add no more than {limit} {tags}").into()),
        _ => None,
    }
}

pub fn set_tags_error<'a>(event: &Event, tags_error: impl Fn(&str, u32) -> Option<Cow<'a, str>>) -> Option<()> {
    let control = event.target()?.maybe_into_element()?;
    let detail = Reflect::get(event, &"detail".into()).ok()?;
    let reason = Reflect::get(&detail, &"reason".into()).ok()?.as_string()?;
    let limit = Reflect::get(&detail, &if reason == REASON_TOO_FEW { "min" } else { "max" }.into())
        .ok()?
        .as_f64()?;
    form::set_error(&control, tags_error(&reason, limit as _).as_deref())
}

/// Installs the announcements: what the components report is said to screen
/// readers.
///
/// An event that has been canceled is not announced, so an application can
/// answer some of them itself and leave the rest to this listener. It hears
/// an event on the document, after the listeners on the elements have: a
/// listener on the document that cancels has to be installed before this one.
pub fn listen_announcements_with(
    event_message: impl Fn(&Event) -> Option<Cow<'static, str>> + Clone + 'static,
    selection_text: impl Fn(usize) -> Cow<'static, str> + 'static,
    tags_error: impl Fn(&str, u32) -> Option<Cow<'static, str>> + 'static,
) {
    let document = dom::existing::document();

    for event_type in [
        event::COPY,
        event::COPY_ERROR,
        event::CLEAR,
        event::DESELECT,
        event::ADD_FILES,
        event::REMOVE_FILE,
        event::ADD_TAGS,
        event::REMOVE_TAG,
        event::DUPLICATE_TAG,
    ] {
        let event_message = event_message.clone();
        document.add_steady_event_listener(event_type, move |event| {
            if !event.default_prevented()
                && let Some(message) = event_message(&event)
            {
                announce(&message);
            }
        });
    }

    // Not an announcement, but a text for screen readers all the same: what a
    // `multiple` select reads as its value
    document.add_steady_event_listener(event::SELECTION_CHANGE, move |event| {
        if !event.default_prevented() {
            describe_selection(&event, &selection_text);
        }
    });

    // Not an announcement either: the words of an error only the component
    // can tell, which the browser shows
    document.add_steady_event_listener(event::TAGS_VALIDITY, move |event| {
        set_tags_error(&event, &tags_error);
    });
}

/// Installs the default announcements: what the components report is said to
/// screen readers in English.
pub fn listen_announcements() {
    listen_announcements_with(default_event_message, selection_text, tags_error);
}

#[cfg(test)]
mod tests {
    use super::{added_message, removed_message, selection_text, tags_error};
    use crate::component::tag_input::{REASON_TOO_FEW, REASON_TOO_MANY};

    #[test]
    fn default_messages() {
        assert_eq!(removed_message("report.pdf"), "report.pdf removed");
        assert_eq!(selection_text(0), "");
        assert_eq!(selection_text(1), "1 option selected");
        assert_eq!(selection_text(3), "3 options selected");
        assert_eq!(tags_error(REASON_TOO_FEW, 1).as_deref(), Some("Add at least 1 tag"));
        assert_eq!(
            tags_error(REASON_TOO_MANY, 3).as_deref(),
            Some("Add no more than 3 tags")
        );
        assert_eq!(tags_error("other", 3), None);
        assert_eq!(added_message(&[]), None);
        assert_eq!(added_message(&["a.txt".to_string()]).as_deref(), Some("a.txt added"));
        assert_eq!(
            added_message(&["a.txt".to_string(), "b.txt".to_string()]).as_deref(),
            Some("2 files added")
        );
    }
}
