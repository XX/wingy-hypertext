//! Client-side behavior for the `Divider` layout: the accessible name of a
//! labeled divider.

use const_format::concatcp;
use wasm_dom as dom;
use wingy_hypertext::class::{DIVIDER, DIVIDER_LABEL, WITH_LABEL};

/// Set on a divider named here, to tell its name from one the markup gave.
const NAMED_BY_LABEL: &str = "data-named-by-label";

/// Names every labeled divider on the page by the text of its label: the
/// children of a separator are presentational, so the label is not announced
/// by itself. A name given in the markup is left alone, and a label without
/// text — a decorative icon — names nothing. Run it after every render.
pub fn init_dividers() {
    for divider in dom::existing::select_all_elements(concatcp!('.', DIVIDER, '.', WITH_LABEL)) {
        if divider.has_attribute("aria-label") && !divider.has_attribute(NAMED_BY_LABEL) {
            continue;
        }

        let text = divider
            .query_selector(concatcp!(":scope > .", DIVIDER_LABEL))
            .ok()
            .flatten()
            .and_then(|label| label.text_content())
            .unwrap_or_default();

        match text.trim() {
            "" => {
                divider.remove_attribute("aria-label").ok();
                divider.remove_attribute(NAMED_BY_LABEL).ok();
            },
            text => {
                divider.set_attribute("aria-label", text).ok();
                divider.set_attribute(NAMED_BY_LABEL, "").ok();
            },
        }
    }
}
