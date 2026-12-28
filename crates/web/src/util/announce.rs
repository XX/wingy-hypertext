//! Announcements for screen readers: a change that only the eye can see — an
//! icon that turns into a check mark, a file that leaves a list — is told to
//! assistive devices through a live region. A port of `live-announcer.ts` of
//! Web Awesome.
//!
//! There is one visually hidden region per politeness in `<body>`, created on
//! the first announcement and found by its attribute afterwards, so a region
//! that came back with a page restored from the history is used again rather
//! than doubled. Each announcement is a node of its own, so the same message
//! said twice is announced twice, and is removed a while later, so stale text
//! is not read again when the focus comes by.

use js_sys::Date;
use wasm_dom as dom;
use web_sys::Element;
use wingy_hypertext::class::VISUALLY_HIDDEN_FORCE;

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
