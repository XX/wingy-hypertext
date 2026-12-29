use wasm_dom::JsValue;
use web_sys::{CustomEvent, CustomEventInit, Element, Event, EventInit};

pub const CLOSE: &str = "wg-close";
pub const REMOVE: &str = "wg-remove";
pub const SHOW: &str = "wg-show";
pub const HIDE: &str = "wg-hide";
pub const AFTER_SHOW: &str = "wg-after-show";
pub const AFTER_HIDE: &str = "wg-after-hide";
pub const SELECT: &str = "wg-select";
/// Dispatched by an accordion about one of its items, as `wa-accordion` does.
pub const EXPAND: &str = "wg-expand";
pub const AFTER_EXPAND: &str = "wg-after-expand";
pub const COLLAPSE: &str = "wg-collapse";
pub const AFTER_COLLAPSE: &str = "wg-after-collapse";
/// Reported by the slider while its value changes, and once it settles —
/// the native names of a form control, as `wa-slider` uses them.
pub const INPUT: &str = "input";
pub const CHANGE: &str = "change";
/// Reported by the rating while the pointer previews a value, as `wa-hover` of
/// `wa-rating`: the detail carries the `phase` (`start`, `move` or `end`) and
/// the `value`.
pub const HOVER: &str = "wg-hover";
pub const COLOR_SCHEME_CHANGE: &str = "wg-color-scheme-change";

// What a component has done that only the eye can see. The application says
// it to a screen reader in its own words; `util::announce::listen_announcements`
// does it in English. All of them bubble and can be canceled, which keeps the
// default announcement from being made.

/// Reported by a copy button once the value is on the clipboard: the detail
/// carries the `value`.
pub const COPY: &str = "wg-copy";
/// Reported by a copy button that could not copy.
pub const COPY_ERROR: &str = "wg-copy-error";
/// Reported by a select or a tag input emptied by its clear button.
pub const CLEAR: &str = "wg-clear";
/// Reported by a `multiple` select whenever its selection is set, the initial
/// one included: the detail carries the `count` of the selected options and
/// their `labels`. A listener says it in the display input of the select
/// (`component::select::set_display_text`).
pub const SELECTION_CHANGE: &str = "wg-selection-change";
/// Reported by a `multiple` select when a tag is removed: the detail carries
/// the `value` and the `label` of the option.
pub const DESELECT: &str = "wg-deselect";
/// Reported by a tag input before typed text becomes a tag: the detail carries
/// the `inputValue`. Canceling it refuses the tag.
pub const CREATE: &str = "wg-create";
/// Reported by a tag input when tags are added: the detail carries their `values`.
pub const ADD_TAGS: &str = "wg-add-tags";
/// Reported by a tag input when a tag is removed: the detail carries its `value`.
pub const REMOVE_TAG: &str = "wg-remove-tag";
/// Reported by a tag input that refused a tag it already has: the detail
/// carries the `value`.
pub const DUPLICATE_TAG: &str = "wg-duplicate-tag";
/// Reported by a tag input whenever its tags are set: the detail carries the
/// `reason` its number is wrong for (`too-few`, `too-many` or `null`), the
/// `count`, and the `min` and `max` limits. A listener puts the error into
/// words and sets it (`form::set_error`). Not cancelable.
pub const TAGS_VALIDITY: &str = "wg-tags-validity";
/// Reported by a file input when files are dropped in: the detail carries
/// their `names`.
pub const ADD_FILES: &str = "wg-add-files";
/// Reported by a file input when a file is removed from its list: the detail
/// carries its `name`.
pub const REMOVE_FILE: &str = "wg-remove-file";

pub fn dispatch(element: &Element, event_type: &str, bubbles: bool) -> Result<bool, JsValue> {
    let init = EventInit::new();
    init.set_bubbles(bubbles);

    let event = Event::new_with_event_init_dict(event_type, &init)?;
    element.dispatch_event(&event)
}

/// Dispatches a `CustomEvent` carrying `detail`. Returns `true` when the event
/// was *not* canceled (no listener called `preventDefault`), matching the sense
/// of `EventTarget.dispatchEvent`.
pub fn dispatch_custom(
    element: &Element,
    event_type: &str,
    bubbles: bool,
    cancelable: bool,
    detail: &JsValue,
) -> Result<bool, JsValue> {
    let init = CustomEventInit::new();
    init.set_bubbles(bubbles);
    init.set_cancelable(cancelable);
    init.set_detail(detail);

    let event = CustomEvent::new_with_event_init_dict(event_type, &init)?;
    element.dispatch_event(&event)
}
