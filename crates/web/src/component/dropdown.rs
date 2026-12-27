//! A `Dropdown` behavior: opening and closing the menu with animations,
//! selection (including checkable items and links), submenus opened by pointer
//! and keyboard, and closing on outside interaction. The menu is anchored with
//! the popup helper (`helper::popup`), and the state lives entirely in the DOM
//! (classes and attributes), matching the markup produced by
//! `wingy_hypertext::component::dropdown`.
//!
//! The rest of the behavior is in the submodules: the keyboard (`keyboard`),
//! the dropdown as a context menu (`context`), and the way of a mouse to an
//! open submenu (`aim`).

mod aim;
mod context;
mod keyboard;

use std::cell::Cell;

use const_format::concatcp;
use js_sys::Object;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use wasm_dom as dom;
use wasm_dom::correct::JsObjectAccess;
use wasm_dom::correct::access::{CastToElement, CastToHtmlElement};
use wasm_dom::event::EventListener;
use web_sys::{AddEventListenerOptions, Element, Event, KeyboardEvent, MouseEvent, MouseEventInit};
use wingy_hypertext::class::{
    ACTIVE, CHECKBOX_ADJACENT, CHECKED, CONTEXT_MENU_OPEN, DROPDOWN, DROPDOWN_ITEM, DROPDOWN_ITEM_LABEL,
    DROPDOWN_ITEM_LINK, DROPDOWN_MENU, DROPDOWN_SUBMENU, HIDE, OPEN, POPUP, POPUP_BODY, POPUP_HOVER_BRIDGE, SHOW,
    SUBMENU_ADJACENT, SUBMENU_OPEN,
};

use self::aim::{cancel_aim, handle_mouse_move, handle_mouse_over};
pub use self::context::open_context_menu;
use self::context::{
    CONTEXT_AREA_OPEN_SELECTOR, Context, RELEASE_GUARD, cancel_long_press, context_area, focus_target,
    handle_contextmenu, handle_pointerdown, handle_pointermove, handle_release_click, set_context, unmark_context_area,
};
use self::keyboard::handle_keydown;
use crate::helper::popup;
use crate::util::animate::animate_with_class;
pub use crate::util::class::{is_disabled, is_open};
use crate::util::convert::bool_to_str;
use crate::util::direction::{is_rtl, observe_direction_changes};
use crate::util::event;
use crate::util::focus::{focus_without_scroll, scroll_into_view_within};
use crate::util::generation::{bump_generation, generation};

/// A point of the viewport, in CSS pixels.
type Point = (f64, f64);

thread_local! {
    /// Whether a dropdown is open. The state itself is in the DOM; this only
    /// spares the listeners of the mouse and of the scroll, which hear of every
    /// move on the page, from looking it up while no menu is there to serve.
    static ANY_OPEN: Cell<bool> = const { Cell::new(false) };
}

fn any_open() -> bool {
    ANY_OPEN.get()
}

const DROPDOWN_SELECTOR: &str = concatcp!('.', DROPDOWN);
const OPEN_DROPDOWN_SELECTOR: &str = concatcp!(DROPDOWN_SELECTOR, '.', OPEN);
// The menu of the dropdown itself (not of a nested one), the popup it is in,
// and the trigger: the popup's anchor, the child of the popup that isn't part
// of the popup itself.
const MENU_SELECTOR: &str = concatcp!(":scope > .", POPUP, " > .", POPUP_BODY, " > .", DROPDOWN_MENU);
const POPUP_HOST_SELECTOR: &str = concatcp!(":scope > .", POPUP);
const TRIGGER_SELECTOR: &str = concatcp!(
    ":scope > .",
    POPUP,
    " > :not(.",
    POPUP_BODY,
    "):not(.",
    POPUP_HOVER_BRIDGE,
    ")"
);
/// A menu level: the menu or a submenu.
const MENU_LEVEL_SELECTOR: &str = concatcp!('.', DROPDOWN_MENU, ", .", DROPDOWN_SUBMENU);

const ITEM_SELECTOR: &str = concatcp!('.', DROPDOWN_ITEM);
const ACTIVE_ITEM_SELECTOR: &str = concatcp!(ITEM_SELECTOR, '.', ACTIVE);
const OPEN_SUBMENU_ITEM_SELECTOR: &str = concatcp!(ITEM_SELECTOR, '.', SUBMENU_OPEN);
// The parts of a menu level and of an item are their direct children: a
// submenu nests items into their parent item.
const OWN_ITEM_SELECTOR: &str = concatcp!(":scope > ", ITEM_SELECTOR);
const OWN_OPEN_SUBMENU_ITEM_SELECTOR: &str = concatcp!(":scope > ", OPEN_SUBMENU_ITEM_SELECTOR);
const OWN_SUBMENU_SELECTOR: &str = concatcp!(":scope > .", DROPDOWN_SUBMENU);
const OWN_LABEL_SELECTOR: &str = concatcp!(":scope > .", DROPDOWN_ITEM_LABEL);
const OWN_LINK_SELECTOR: &str = concatcp!(":scope > .", DROPDOWN_ITEM_LINK);

// Submenus open next to their item, on the end side of the text direction,
// pulled up slightly so the first submenu item lines up with it.
const SUBMENU_PLACEMENT: &str = "right-start";
const SUBMENU_PLACEMENT_RTL: &str = "left-start";
const SUBMENU_SKIDDING: f64 = -5.0;
const SUBMENU_PADDING: f64 = 8.0;

// The menu of the dropdown itself (not of a nested one).
fn menu(dropdown: &Element) -> Option<Element> {
    dropdown.query_selector(MENU_SELECTOR).ok()?
}

/// Shows or hides a submenu as a popover, so it is painted in the top layer,
/// above the menu that opened it. Both calls throw when the submenu is already
/// in the requested state, which the `submenu-open` class drives anyway.
fn set_submenu_popover_open(submenu: &Element, open: bool) {
    let Some(submenu) = submenu.maybe_as_html() else {
        return;
    };
    if open {
        submenu.show_popover().ok();
    } else {
        submenu.hide_popover().ok();
    }
}

fn popup_host(dropdown: &Element) -> Option<Element> {
    dropdown.query_selector(POPUP_HOST_SELECTOR).ok()?
}

// The trigger is the popup's anchor: the child of the popup that isn't part of
// the popup itself.
fn trigger(dropdown: &Element) -> Option<Element> {
    dropdown.query_selector(TRIGGER_SELECTOR).ok()?
}

/// The items of a single menu level: submenu items live inside their own item,
/// so only direct children belong to `container`.
fn items(container: &Element) -> impl Iterator<Item = Element> {
    dom::correct::select_all_elements_from(container, OWN_ITEM_SELECTOR)
}

fn enabled_items(container: &Element) -> impl Iterator<Item = Element> {
    items(container).filter(|item| !is_disabled(item))
}

fn is_checkbox(item: &Element) -> bool {
    item.get_attribute("role").as_deref() == Some("menuitemcheckbox")
}

fn submenu_of(item: &Element) -> Option<Element> {
    item.query_selector(OWN_SUBMENU_SELECTOR).ok()?
}

fn is_submenu_open(item: &Element) -> bool {
    item.class_list().contains(SUBMENU_OPEN)
}

fn item_label(item: &Element) -> String {
    item.get_attribute("data-label").unwrap_or_else(|| {
        // Only the item's own label: a submenu nests items carrying labels too.
        item.query_selector(OWN_LABEL_SELECTOR)
            .ok()
            .flatten()
            .and_then(|label| label.text_content())
            .unwrap_or_default()
            .trim()
            .to_string()
    })
}

/// Makes `item` the active (highlighted and focused) one. Only a single item of
/// a dropdown is active at a time, across all of its menu levels.
fn set_active_item(dropdown: &Element, item: Option<&Element>) {
    for other in dom::correct::select_all_elements_from(dropdown, ACTIVE_ITEM_SELECTOR) {
        other.class_list().remove_1(ACTIVE).ok();
        other.set_attribute("tabindex", "-1").ok();
    }

    if let Some(item) = item {
        item.class_list().add_1(ACTIVE).ok();
        item.set_attribute("tabindex", "0").ok();
        if let Some(html) = item.maybe_as_html() {
            focus_without_scroll(html);
        }
        // The item's menu level (the menu or a submenu) is the scroll container
        if let Some(menu) = item.parent_element() {
            scroll_into_view_within(item, &menu);
        }
    }
}

fn active_item(dropdown: &Element) -> Option<Element> {
    dropdown.query_selector(ACTIVE_ITEM_SELECTOR).ok()?
}

/// The item of `dropdown` holding the focus.
fn focused_item(dropdown: &Element) -> Option<Element> {
    dom::correct::document().active_element().filter(|focused| {
        focused.class_list().contains(DROPDOWN_ITEM)
            && focused
                .closest(DROPDOWN_SELECTOR)
                .ok()
                .flatten()
                .is_some_and(|owner| owner.is_same_node(Some(dropdown)))
    })
}

/// Gives the keyboard to `item` without marking it: where a pointer has led
/// it — into a submenu it has opened, back to the item of one it has closed.
/// The item holds the focus, so the keys go on from it, and the first of them
/// marks an item as the active one. This is the focus `wa-dropdown-item` takes
/// from a pointer, which the browser draws no ring for.
fn focus_item(dropdown: &Element, item: &Element) {
    set_active_item(dropdown, None);
    if let Some(html) = item.maybe_as_html() {
        focus_without_scroll(html);
    }
}

/// The item the keyboard is on: the active one, or the one a pointer has led
/// the focus to.
fn current_item(dropdown: &Element) -> Option<Element> {
    active_item(dropdown).or_else(|| focused_item(dropdown))
}

/// The menu level the keyboard currently operates on: the one holding the
/// current item, the one holding the focus itself, or the top-level menu.
fn current_menu(dropdown: &Element) -> Option<Element> {
    current_item(dropdown)
        .and_then(|item| item.parent_element())
        .or_else(|| dom::correct::document().active_element())
        .filter(|level| dropdown.contains(Some(level)))
        .filter(|level| {
            let classes = level.class_list();
            classes.contains(DROPDOWN_MENU) || classes.contains(DROPDOWN_SUBMENU)
        })
        .or_else(|| menu(dropdown))
}

/// Gives the focus to the menu that has opened, as `wa-dropdown` looks. Opened
/// from the keyboard or by the page, its first item is the active one. Opened
/// by a pointer, it has no active item — the pointer marks the item it is over
/// by itself — and holds the focus, so the keys work at once: the arrows start
/// from its first or its last item.
fn focus_opened(dropdown: &Element, menu: &Element, by_pointer: bool) {
    if by_pointer {
        set_active_item(dropdown, None);
        if let Some(menu) = menu.maybe_as_html() {
            focus_without_scroll(menu);
        }
    } else {
        set_active_item(dropdown, enabled_items(menu).next().as_ref());
    }
}

//
// Opening and closing
//

/// Shows the menu, animating it in unless the `wg-show` event is canceled: at
/// the trigger, or at the point of `context`. `by_pointer` tells that a pointer
/// has asked for it, not the keyboard.
async fn show(dropdown: Element, context: Option<Context>, by_pointer: bool) -> Option<()> {
    let menu = menu(&dropdown)?;
    if is_open(&dropdown) {
        // An open menu asked for at another point moves there.
        let context = context?;
        set_context(&dropdown, Some(&context));
        popup::reposition(&popup_host(&dropdown)?);
        focus_opened(&dropdown, &menu, by_pointer);
        return Some(());
    }

    // A canceled `wg-show` keeps the dropdown closed.
    if !event::dispatch_custom(&dropdown, event::SHOW, true, true, &JsValue::NULL).unwrap_or(true) {
        return None;
    }

    close_dropdowns_outside(Some(&dropdown));

    let generation = bump_generation(&dropdown);
    set_context(&dropdown, context.as_ref());
    dropdown.class_list().add_1(OPEN).ok();
    ANY_OPEN.set(true);
    if let Some(trigger) = trigger(&dropdown) {
        trigger.set_attribute("aria-expanded", "true").ok();
    }

    // Unhide the menu before activating the popup so the positioning logic
    // measures the real dimensions. A menu that is still fading out — the press
    // of the right button closes it, the context menu event opens it anew —
    // stops doing so.
    menu.class_list().remove_1(HIDE).ok();
    menu.remove_attribute("hidden").ok();
    if let Some(host) = popup_host(&dropdown) {
        popup::set_popup_active(&host, true);
    }

    focus_opened(&dropdown, &menu, by_pointer);

    animate_with_class(&menu, SHOW).await.ok();

    // Closed, or closed and opened anew, while it was fading in: the later
    // request owns the menu now, and reports its own end.
    if self::generation(&dropdown) == generation {
        event::dispatch_custom(&dropdown, event::AFTER_SHOW, true, false, &JsValue::NULL).ok();
    }

    Some(())
}

/// Requests to close the menu. Dispatches a cancelable `wg-hide` carrying the
/// `source` element that triggered the request; when canceled the menu stays open.
///
/// With `restore_focus` the focus goes back to where the menu was asked for
/// from — its trigger, or the area of a context menu — once the menu is sure
/// to close: a canceled `wg-hide` leaves the focus in the menu that stays.
async fn hide(dropdown: Element, source: Element, restore_focus: bool) -> Option<()> {
    let menu = menu(&dropdown)?;
    if !is_open(&dropdown) {
        return None;
    }

    let detail = Object::new();
    detail.set("source", source);

    if !event::dispatch_custom(&dropdown, event::HIDE, true, true, detail.as_ref()).unwrap_or(true) {
        return None;
    }

    // Read before the area of a context menu is unmarked
    let focus_target = restore_focus.then(|| focus_target(&dropdown)).flatten();
    let generation = bump_generation(&dropdown);

    RELEASE_GUARD.set(false);
    cancel_aim();
    close_all_submenus(&dropdown);
    dropdown.class_list().remove_1(OPEN).ok();
    ANY_OPEN.set(open_dropdowns().next().is_some());
    unmark_context_area(&dropdown);
    set_active_item(&dropdown, None);
    if let Some(trigger) = trigger(&dropdown) {
        trigger.set_attribute("aria-expanded", "false").ok();
    }
    if let Some(focus_target) = focus_target {
        focus_without_scroll(&focus_target);
    }

    animate_with_class(&menu, HIDE).await.ok();

    // The menu has been asked to open, or to close once more, while it was
    // fading out: that request owns it now, and reports its own end.
    if self::generation(&dropdown) == generation {
        menu.set_attribute("hidden", "").ok();
        if let Some(host) = popup_host(&dropdown) {
            popup::set_popup_active(&host, false);
            // The menu stays at its point while it fades out.
            popup::set_anchor_point(&host, None);
        }

        event::dispatch_custom(&dropdown, event::AFTER_HIDE, true, false, &JsValue::NULL).ok();
    }

    Some(())
}

/// Opens or closes the dropdown; `source` is reported to `wg-hide` listeners.
pub fn set_dropdown_open(dropdown: &Element, open: bool, source: &Element) {
    let dropdown = dropdown.clone();
    let source = source.clone();
    spawn_local(async move {
        if open {
            show(dropdown, None, false).await;
        } else {
            hide(dropdown, source, false).await;
        }
    });
}

/// Closes the dropdown and gives the focus back to its trigger, or to the area
/// of a context menu: for a menu closed from the inside, by a choice or a key.
fn close_and_restore_focus(dropdown: &Element, source: &Element) {
    let dropdown = dropdown.clone();
    let source = source.clone();
    spawn_local(async move {
        hide(dropdown, source, true).await;
    });
}

fn open_dropdowns() -> impl Iterator<Item = Element> {
    dom::correct::select_all_elements(OPEN_DROPDOWN_SELECTOR)
}

/// Closes every open dropdown that does not contain `target`.
fn close_dropdowns_outside(target: Option<&Element>) {
    for dropdown in open_dropdowns() {
        let contains_target = target.is_some_and(|target| dropdown.contains(Some(target)));
        if !contains_target {
            set_dropdown_open(&dropdown, false, &dropdown);
        }
    }
}

//
// Submenus
//

/// Positions a submenu next to its item: to the end side (the left one in
/// right-to-left), flipped and shifted to stay in the viewport.
fn position_submenu(item: &Element, submenu: &Element) -> Option<()> {
    let rtl = is_rtl(item);
    let mut config = popup::PopupConfig::new(if rtl { SUBMENU_PLACEMENT_RTL } else { SUBMENU_PLACEMENT });
    config.rtl = rtl;
    config.skidding = SUBMENU_SKIDDING;
    config.flip = true;
    config.shift = true;
    // Over its item if it has to: on a narrow screen neither side of the item
    // has room for a submenu, and a part of it out of view can't be reached
    config.shift_main = true;
    config.shift_padding = SUBMENU_PADDING;
    config.auto_size = Some("vertical".to_string());
    config.auto_size_padding = SUBMENU_PADDING;

    let floating = submenu.maybe_as_html()?;
    let (side, align) = popup::place(item, floating, &config, submenu)?;
    submenu
        .set_attribute("data-placement", &popup::placement_str(side, align))
        .ok();

    Some(())
}

/// Keeps the open submenus anchored to their items while the page scrolls or
/// resizes — the popup helper does the same for the menus themselves.
fn reposition_open_submenus() {
    let Ok(list_items) = dom::correct::document().query_selector_all(OPEN_SUBMENU_ITEM_SELECTOR) else {
        return;
    };
    for item in dom::elements(list_items) {
        if let Some(submenu) = submenu_of(&item) {
            position_submenu(&item, &submenu);
        }
    }
}

/// Opens the submenu of `item`. The keyboard follows a submenu that opens, as
/// in `wa-dropdown-item`: it goes to its first item, whether a key or a pointer
/// has opened it. `focus_first` tells that a key has: the item is marked as the
/// active one then, and a submenu that is open already takes the keyboard too.
/// A pointer moving over the item of an open submenu must not take the keyboard
/// back to the first item of it.
async fn open_submenu(item: Element, focus_first: bool) -> Option<()> {
    let submenu = submenu_of(&item)?;
    if is_disabled(&item) {
        return None;
    }

    // Only one submenu of a level stays open at a time.
    if let Some(dropdown) = item.closest(DROPDOWN_SELECTOR).ok().flatten() {
        close_submenus_outside(&dropdown, &item);
    }

    let opened_now = !is_submenu_open(&item);
    if opened_now {
        item.class_list().add_1(SUBMENU_OPEN).ok();
        item.set_attribute("aria-expanded", "true").ok();
        // A submenu that is still fading out stops doing so: its hide
        // animation would override the show one.
        submenu.class_list().remove_1(HIDE).ok();
        submenu.remove_attribute("hidden").ok();
        set_submenu_popover_open(&submenu, true);
        position_submenu(&item, &submenu);

        animate_with_class(&submenu, SHOW).await.ok();
    }

    // Closed while it was fading in, by itself or with a submenu it is nested
    // in: there is nothing to focus in it.
    if !is_submenu_open(&item) {
        return Some(());
    }

    // The keyboard may have moved into the submenu while it was fading in
    let dropdown = item.closest(DROPDOWN_SELECTOR).ok()??;
    let holds_keyboard = current_item(&dropdown).is_some_and(|current| submenu.contains(Some(&current)));
    if holds_keyboard {
        return Some(());
    }

    let first = enabled_items(&submenu).next();
    if focus_first {
        set_active_item(&dropdown, first.as_ref());
    } else if opened_now && let Some(first) = &first {
        focus_item(&dropdown, first);
    }

    Some(())
}

/// Closes the submenu of `item`, animating it out, along with the submenus
/// open inside of it. A submenu the keyboard is in gives it back to `item`.
async fn close_submenu(item: Element) -> Option<()> {
    let submenu = submenu_of(&item)?;
    if !is_submenu_open(&item) {
        return None;
    }

    // Nested submenus close from the inside out.
    for nested in dom::correct::select_all_elements_from(&submenu, OWN_OPEN_SUBMENU_ITEM_SELECTOR) {
        close_submenu_now(&nested);
    }

    item.class_list().remove_1(SUBMENU_OPEN).ok();
    item.set_attribute("aria-expanded", "false").ok();

    // The keyboard was in the submenu: the item it is on is about to be hidden,
    // and the keys would go on moving along the hidden level. The keyboard
    // returns to the item of the submenu, as the key that leaves it does and
    // as `wa-dropdown-item` does when a pointer closes its submenu. The item
    // is marked only if the one the keyboard leaves was.
    if let Some(dropdown) = item.closest(DROPDOWN_SELECTOR).ok().flatten()
        && let Some(current) = current_item(&dropdown)
        && submenu.contains(Some(&current))
    {
        if current.class_list().contains(ACTIVE) {
            set_active_item(&dropdown, Some(&item));
        } else {
            focus_item(&dropdown, &item);
        }
    }

    animate_with_class(&submenu, HIDE).await.ok();

    if !is_submenu_open(&item) {
        submenu.set_attribute("hidden", "").ok();
        set_submenu_popover_open(&submenu, false);
    }

    Some(())
}

/// Closes a submenu without animating it, for resetting stale state.
fn close_submenu_now(item: &Element) {
    let Some(submenu) = submenu_of(item) else {
        return;
    };

    for nested in dom::correct::select_all_elements_from(&submenu, OWN_OPEN_SUBMENU_ITEM_SELECTOR) {
        close_submenu_now(&nested);
    }

    item.class_list().remove_1(SUBMENU_OPEN).ok();
    item.set_attribute("aria-expanded", "false").ok();
    submenu.class_list().remove_2(SHOW, HIDE).ok();
    submenu.set_attribute("hidden", "").ok();
    set_submenu_popover_open(&submenu, false);
}

fn close_all_submenus(dropdown: &Element) {
    for item in dom::correct::select_all_elements_from(dropdown, OPEN_SUBMENU_ITEM_SELECTOR) {
        close_submenu_now(&item);
    }
}

/// Closes the open submenus that don't lead to `item`, so moving along a menu
/// level collapses the submenu of the item left behind.
fn close_submenus_outside(dropdown: &Element, item: &Element) {
    for open in dom::correct::select_all_elements_from(dropdown, OPEN_SUBMENU_ITEM_SELECTOR) {
        if !open.contains(Some(item)) {
            spawn_local(async move {
                close_submenu(open).await;
            });
        }
    }
}

/// The deepest open submenu item, i.e. the top of the submenu stack.
fn deepest_open_submenu(dropdown: &Element) -> Option<Element> {
    let items = dropdown.query_selector_all(OPEN_SUBMENU_ITEM_SELECTOR).ok()?;
    items
        .length()
        .checked_sub(1)
        .and_then(|index| items.get(index).map(CastToElement::maybe_into_element))?
}

//
// Selection
//

/// A click with the modifier keys of `source`: the keys held while an item was
/// selected go on to what the selection does.
fn click_as(source: Option<&Event>, bubbles: bool) -> Option<MouseEvent> {
    let init = MouseEventInit::new();
    init.set_bubbles(bubbles);
    init.set_cancelable(true);
    // As a click of a pointer is
    init.set_composed(true);
    init.set_view(Some(&dom::correct::window()));

    let modifiers = match source {
        Some(source) => source
            .dyn_ref::<MouseEvent>()
            .map(|mouse| (mouse.alt_key(), mouse.ctrl_key(), mouse.meta_key(), mouse.shift_key()))
            .or_else(|| {
                source
                    .dyn_ref::<KeyboardEvent>()
                    .map(|key| (key.alt_key(), key.ctrl_key(), key.meta_key(), key.shift_key()))
            }),
        None => None,
    };
    if let Some((alt, ctrl, meta, shift)) = modifiers {
        init.set_alt_key(alt);
        init.set_ctrl_key(ctrl);
        init.set_meta_key(meta);
        init.set_shift_key(shift);
    }

    MouseEvent::new_with_mouse_event_init_dict("click", &init).ok()
}

/// Follows the link of a selected item by clicking the hidden `<a>` in it, as
/// `wa-dropdown-item` does: with the modifier keys of the click that selected
/// the item, so [Ctrl] or [Meta] opens a new tab (a browser may ignore the
/// modifiers of a click made by a script). An item with a submenu never
/// navigates.
///
/// The link is clicked once the click that selected the item has been heard by
/// everyone, so that any of its listeners can cancel the navigation with
/// `preventDefault()`, as it would cancel one of a real link. Only a click
/// tells that: the default of a key press is prevented by the menu itself.
fn navigate(item: &Element, source: Option<&Event>) -> Option<()> {
    if is_disabled(item) || submenu_of(item).is_some() {
        return None;
    }
    let link = item.query_selector(OWN_LINK_SELECTOR).ok()??;
    // It doesn't bubble: the click would otherwise select the item once more.
    let click = click_as(source, false)?;
    let source = source.filter(|source| source.is_instance_of::<MouseEvent>()).cloned();

    dom::set_timeout(
        move || {
            if !source.is_some_and(|source| source.default_prevented()) {
                link.dispatch_event(&click).ok();
            }
        },
        0,
    )
    .ok()?;

    Some(())
}

/// Toggles a checkable item, emits `wg-select`, and unless the event was
/// canceled follows the link of the item and closes the dropdown. `source` is
/// the click that selects the item.
fn make_selection(dropdown: &Element, item: &Element, source: Option<&Event>) -> Option<()> {
    if is_disabled(item) {
        return None;
    }

    if is_checkbox(item) {
        let checked = !item.class_list().contains(CHECKED);
        item.class_list().toggle_with_force(CHECKED, checked).ok();
        item.set_attribute("aria-checked", bool_to_str(checked)).ok();
    }

    let detail = Object::new();
    detail.set("item", item.clone());
    if let Some(value) = item.get_attribute("data-value") {
        detail.set("value", value);
    }
    if let Some(area) = context_area(dropdown) {
        detail.set("area", area);
    }

    let selected = event::dispatch_custom(dropdown, event::SELECT, true, true, detail.as_ref()).unwrap_or(true);
    if selected {
        navigate(item, source);
        close_and_restore_focus(dropdown, item);
    }

    Some(())
}

//
// Event handlers
//

/// Activates the trigger, selects items and opens submenus.
fn handle_click(event: &Event) -> Option<()> {
    let target = event.target()?.maybe_into_element()?;
    let dropdown = target.closest(DROPDOWN_SELECTOR).ok()??;

    if let Some(item) = target.closest(ITEM_SELECTOR).ok().flatten() {
        if is_disabled(&item) {
            return Some(());
        }

        if submenu_of(&item).is_some() {
            spawn_local(async move {
                open_submenu(item, false).await;
            });
        } else {
            make_selection(&dropdown, &item, Some(event));
        }
        return Some(());
    }

    // Clicks inside the menu that don't hit an item change nothing
    if target.closest(MENU_LEVEL_SELECTOR).ok()?.is_some() {
        return Some(());
    }

    // A click of a pointer counts its presses; one made by a key has none.
    let by_pointer = event.dyn_ref::<MouseEvent>().is_some_and(|mouse| mouse.detail() > 0);
    if by_pointer && !is_open(&dropdown) {
        spawn_local(async move {
            show(dropdown, None, true).await;
        });
    } else {
        set_dropdown_open(&dropdown, !is_open(&dropdown), &target);
    }
    Some(())
}

/// Closes the dropdowns the pointer went down outside of.
fn handle_mousedown(event: &Event) -> Option<()> {
    // The mouse events a browser makes up for a lifted finger are not a press.
    if RELEASE_GUARD.get() {
        return None;
    }

    let target = event.target().and_then(|target| target.maybe_into_element());
    close_dropdowns_outside(target.as_ref());
    Some(())
}

/// Opens the submenu of the hovered item and collapses the submenus left behind.
fn hover_item(item: &Element) -> Option<()> {
    let dropdown = item.closest(DROPDOWN_SELECTOR).ok()??;
    if !is_open(&dropdown) {
        return None;
    }

    if submenu_of(item).is_some() && !is_disabled(item) {
        let item = item.clone();
        spawn_local(async move {
            open_submenu(item, false).await;
        });
    } else {
        close_submenus_outside(&dropdown, item);
    }

    Some(())
}

//
// Initialization
//

/// Tells the items of a menu level, and of the levels below it, of each other
/// — what `wa-dropdown` does when the items are slotted in, and what an item
/// can't know while it renders:
///
/// - when one of them is checkable or opens a submenu, the others reserve the same space
///   (`checkbox-adjacent`/`submenu-adjacent`);
/// - each one gets its place among them (`aria-posinset`/`aria-setsize`), for a screen reader to announce "2 of 5". The
///   headings and the dividers between the items are in the way of counting them from the markup.
fn sync_level_items(container: &Element) {
    let items: Vec<_> = items(container).collect();
    let has_checkbox = items.iter().any(is_checkbox);
    let has_submenu = items.iter().any(|item| submenu_of(item).is_some());
    let size = items.len().to_string();

    for (index, item) in items.iter().enumerate() {
        item.class_list()
            .toggle_with_force(CHECKBOX_ADJACENT, has_checkbox)
            .ok();
        item.class_list().toggle_with_force(SUBMENU_ADJACENT, has_submenu).ok();
        item.set_attribute("aria-posinset", &(index + 1).to_string()).ok();
        item.set_attribute("aria-setsize", &size).ok();

        if let Some(submenu) = submenu_of(item) {
            sync_level_items(&submenu);
        }
    }
}

/// Synchronizes every `.dropdown` on the page with its markup state: resets a
/// stale open menu, prepares the trigger, aligns the items, and opens the
/// dropdowns rendered with `data-open`. Run it after every render.
pub fn init_dropdowns() {
    let Ok(dropdowns) = dom::correct::document().query_selector_all(DROPDOWN_SELECTOR) else {
        return;
    };

    ANY_OPEN.set(false);

    // No menu is open after a render, so no area has one.
    for area in dom::correct::select_all_elements(CONTEXT_AREA_OPEN_SELECTOR) {
        area.class_list().remove_1(CONTEXT_MENU_OPEN).ok();
    }

    for dropdown in dom::elements(dropdowns) {
        dropdown.class_list().remove_1(OPEN).ok();
        close_all_submenus(&dropdown);

        if let Some(menu) = menu(&dropdown) {
            menu.class_list().remove_2(SHOW, HIDE).ok();
            menu.set_attribute("hidden", "").ok();
            sync_level_items(&menu);
        }
        if let Some(host) = popup_host(&dropdown) {
            popup::set_popup_active(&host, false);
            popup::set_anchor_point(&host, None);
        }
        if let Some(trigger) = trigger(&dropdown) {
            trigger.set_attribute("aria-haspopup", "menu").ok();
            trigger.set_attribute("aria-expanded", "false").ok();
        }

        if dropdown.has_attribute("data-open") {
            set_dropdown_open(&dropdown, true, &dropdown);
        }
    }
}

/// Installs the document-level listeners that drive all dropdowns on the page.
pub fn listen_dropdowns() {
    let document = dom::correct::document();

    observe_direction_changes(reposition_open_submenus);

    document.add_steady_event_listener("click", |event| {
        handle_click(&event);
    });
    document.add_steady_event_listener("mousedown", |event| {
        handle_mousedown(&event);
    });
    // The pointer events rather than the mouse ones: they tell a mouse from a
    // finger, which hovers nothing.
    document.add_steady_event_listener("pointerover", |event| {
        handle_mouse_over(&event);
    });
    document.add_steady_event_listener("pointermove", |event| {
        handle_mouse_move(&event);
    });
    document.add_steady_event_listener("contextmenu", |event| {
        handle_contextmenu(&event);
    });

    // Before anything on the page hears of the press or of the click.
    let capture = AddEventListenerOptions::new();
    capture.set_capture(true);
    // And of a key: an open menu takes its keys first, whatever the order the
    // listeners of the page were installed in. A key it handles goes no
    // further, so [Escape] closes the menu and not the dialog it is in.
    document.add_steady_event_listener_with_options(
        "keydown",
        |event| {
            RELEASE_GUARD.set(false);
            // The keyboard takes the menu over from a mouse that was crossing it
            cancel_aim();
            handle_keydown(&event);
        },
        &capture,
    );
    document.add_steady_event_listener_with_options(
        "pointerdown",
        |event| {
            handle_pointerdown(&event);
        },
        &capture,
    );
    document.add_steady_event_listener_with_options(
        "click",
        |event| {
            handle_release_click(&event);
        },
        &capture,
    );
    document.add_steady_event_listener_with_options(
        "pointermove",
        |event| {
            handle_pointermove(&event);
        },
        &capture,
    );
    for lifted in ["pointerup", "pointercancel"] {
        document.add_steady_event_listener_with_options(lifted, |_| cancel_long_press(), &capture);
    }

    // Scroll events don't bubble, but they do capture, so a capturing listener
    // on the window sees scrolling of any nested container too.
    let window = dom::correct::window();
    let options = AddEventListenerOptions::new();
    options.set_capture(true);
    options.set_passive(true);
    window.add_steady_event_listener_with_options(
        "scroll",
        |_| {
            // The finger that is down is scrolling.
            cancel_long_press();
            if any_open() {
                reposition_open_submenus();
            }
        },
        &options,
    );
    window.add_steady_event_listener("resize", |_| {
        if any_open() {
            reposition_open_submenus();
        }
    });
}
