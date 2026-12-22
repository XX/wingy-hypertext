//! The color scheme selectors, offering the light, dark and system schemes: an
//! icon button opening a menu, like the one in the Web Awesome docs, and a group
//! of button radios.

use const_format::concatcp;
use wasm_bindgen::JsCast;
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::JsObjectAccess;
use wasm_dom::existing::access::CastToElement;
use web_sys::{CustomEvent, Event, HtmlInputElement};
use wingy_hypertext::class::{CHECKED, COLOR_SCHEME_RADIO_GROUP, COLOR_SCHEME_SELECTOR, CONTROL, DROPDOWN_ITEM};
use wingy_hypertext::component::color_scheme_selector::ColorScheme;

use crate::util::color_scheme::{color_scheme, listen_color_scheme, set_color_scheme};
use crate::util::event;
use crate::util::id::ensure_id;

/// Applies the stored color scheme, checks the matching option of the selectors
/// and switches the scheme on selection.
pub fn listen_color_scheme_selector() {
    listen_color_scheme();
    sync_selectors(color_scheme());

    let document = dom::existing::document();
    document.add_steady_event_listener(event::SELECT, |event| {
        handle_select(&event);
    });
    document.add_steady_event_listener(event::CHANGE, |event| {
        handle_change(&event);
    });
}

/// Checks the option of the stored scheme in selectors added after
/// [`listen_color_scheme_selector`], e.g. by an htmx swap.
pub fn init_color_scheme_selectors() {
    sync_selectors(color_scheme());
}

fn handle_select(event: &Event) -> Option<()> {
    let dropdown = event.target()?.maybe_into_element()?;
    if !dropdown.class_list().contains(COLOR_SCHEME_SELECTOR) {
        return None;
    }

    let custom: &CustomEvent = event.dyn_ref()?;
    let value = custom.detail().get("value").as_string()?;
    let scheme = ColorScheme::parse(&value)?;

    select_scheme(scheme);

    Some(())
}

fn handle_change(event: &Event) -> Option<()> {
    let radio: HtmlInputElement = event.target()?.dyn_into().ok()?;
    radio.closest(concatcp!('.', COLOR_SCHEME_RADIO_GROUP)).ok()??;

    select_scheme(ColorScheme::parse(&radio.value())?);

    Some(())
}

fn select_scheme(scheme: ColorScheme) {
    set_color_scheme(scheme);
    sync_selectors(scheme);
}

/// Checks the option of `scheme` in every selector of the page.
fn sync_selectors(scheme: ColorScheme) {
    sync_menus(scheme);
    sync_radio_groups(scheme);
}

/// Checks the item of `scheme` only: selecting a checkable item toggles it, so
/// the selected one is re-checked and the others are unchecked.
fn sync_menus(scheme: ColorScheme) {
    const SELECTOR: &str = concatcp!(
        '.',
        COLOR_SCHEME_SELECTOR,
        " .",
        DROPDOWN_ITEM,
        "[role=menuitemcheckbox]"
    );

    for item in dom::existing::select_all_elements(SELECTOR) {
        let checked = item.get_attribute("data-value").as_deref() == Some(scheme.as_ref());
        item.class_list().toggle_with_force(CHECKED, checked).ok();
        item.set_attribute("aria-checked", if checked { "true" } else { "false" })
            .ok();
    }
}

/// Checks the radio of `scheme` in every group. The radios rendered without a
/// name first get one unique to their group: only then do they exclude each
/// other, and not the radios of another group.
fn sync_radio_groups(scheme: ColorScheme) {
    for group in dom::existing::select_all_elements(concatcp!('.', COLOR_SCHEME_RADIO_GROUP)) {
        let radios = dom::existing::select_all_elements_from(&group, concatcp!('.', CONTROL, "[type=radio]"))
            .filter_map(|radio| radio.dyn_into::<HtmlInputElement>().ok());

        for radio in radios {
            if radio.name().is_empty() {
                radio.set_name(&ensure_id(&group, COLOR_SCHEME_RADIO_GROUP));
            }
            radio.set_checked(radio.value() == scheme.as_ref());
        }
    }
}
