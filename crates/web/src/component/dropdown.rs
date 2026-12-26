//! A `Dropdown` behavior: opening and closing the menu with animations,
//! selection (including checkable items), submenus opened by pointer and
//! keyboard, keyboard navigation with type-to-select, and closing on outside
//! interaction. The menu is anchored with the popup helper (`helper::popup`),
//! and the state lives entirely in the DOM (classes and attributes), matching
//! the markup produced by `wingy_hypertext::component::dropdown`.
//!
//! A dropdown is also a context menu: an element carrying
//! `data-context-menu="<dropdown id>"` is an area that opens the dropdown where
//! the pointer is on `contextmenu` — the right button, a long press, the menu
//! key. The same dropdown may still have its trigger, and may have none at all.
//! A long press is also timed here, for the engines that report none (WebKit on
//! iOS): whichever comes first opens the menu.

use std::cell::Cell;

use const_format::concatcp;
use js_sys::Object;
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::spawn_local;
use wasm_dom as dom;
use wasm_dom::correct::JsObjectAccess;
use wasm_dom::correct::access::{CastToElement, CastToHtmlElement};
use wasm_dom::event::EventListener;
use web_sys::{
    AddEventListenerOptions, Element, Event, HtmlElement, KeyboardEvent, MouseEvent, MouseEventInit, PointerEvent,
};
use wingy_hypertext::class::{CONTEXT_MENU_OPEN, DROPDOWN_ITEM_LINK};
use wingy_hypertext::component::dropdown::CONTEXT_MENU_ATTR;

use crate::helper::popup;
use crate::util::animate::animate_with_class;
pub use crate::util::class::{is_disabled, is_open};
use crate::util::convert::bool_to_str;
use crate::util::direction::{is_rtl, observe_direction_changes};
use crate::util::event;
use crate::util::focus::{focus_without_scroll, scroll_into_view_within};
use crate::util::typeahead::{TypeaheadKey, typeahead_buffer, update_typeahead_buffer};

// Submenus open next to their item, on the end side of the text direction,
// pulled up slightly so the first submenu item lines up with it.
const SUBMENU_PLACEMENT: &str = "right-start";
const SUBMENU_PLACEMENT_RTL: &str = "left-start";
const SUBMENU_SKIDDING: f64 = -5.0;
const SUBMENU_PADDING: f64 = 8.0;

const CONTEXT_AREA_SELECTOR: &str = concatcp!('[', CONTEXT_MENU_ATTR, ']');
const CONTEXT_AREA_OPEN_SELECTOR: &str = concatcp!('.', CONTEXT_MENU_OPEN);

/// How long a finger stays down before it asks for a context menu: a little
/// over what the browsers that report a long press themselves take, so their
/// `contextmenu` comes first and this is only the fallback.
const LONG_PRESS_MS: i32 = 600;

/// How far a finger may drift during a long press, in pixels, before it is a
/// drag or a scroll instead.
const LONG_PRESS_SLOP: f64 = 10.0;

/// A finger that is down on a context menu area: the timer that opens the menu
/// when it stays, and where it went down.
#[derive(Copy, Clone)]
struct LongPress {
    timer: i32,
    point: (f64, f64),
}

/// A point of the viewport, in CSS pixels.
type Point = (f64, f64);

thread_local! {
    static LONG_PRESS: Cell<Option<LongPress>> = const { Cell::new(None) };

    /// Whether the last press was not of a mouse: a finger or a pen, whose long
    /// press is what asks for a context menu.
    static TOUCH_PRESS: Cell<bool> = const { Cell::new(false) };

    /// Set while the finger that opened a context menu by a long press is still
    /// down. Lifting it is not a choice: until the next press or key, a click on
    /// the menu or on its area is dropped and the menu is not closed as if the
    /// press were outside of it.
    static RELEASE_GUARD: Cell<bool> = const { Cell::new(false) };

    /// Two points the mouse has been at lately, the older one first, each
    /// [`AIM_STEP`] or more from the next: the older one is the point the mouse
    /// is heading from. Its last move alone tells no direction — a hand moving
    /// across the screen goes a pixel down as often as a pixel aside.
    static TRAIL: Cell<Option<(Point, Point)>> = const { Cell::new(None) };

    /// The pending hover of an item the mouse is crossing on its way to an open
    /// submenu: see [`is_aiming`].
    static AIM_TIMER: Cell<Option<i32>> = const { Cell::new(None) };
}

/// How long an item crossed on the way to a submenu waits to be hovered, in
/// milliseconds: a mouse that stops on it, or turns away from the submenu,
/// hovers it after all.
const AIM_DELAY: i32 = 100;

/// How far the mouse goes before the point it is heading from follows it, in
/// CSS pixels.
const AIM_STEP: f64 = 4.0;

/// How far beyond the top and the bottom of a submenu the mouse may aim, in
/// CSS pixels: a hand doesn't move in a straight line.
const AIM_SLACK: f64 = 4.0;

/// What a dropdown is opened by as a context menu: the area it was asked for on
/// and the point of the viewport to open at.
struct Context {
    area: Element,
    point: (f64, f64),
}

// The menu of the dropdown itself (not of a nested one).
fn menu(dropdown: &Element) -> Option<Element> {
    dropdown
        .query_selector(":scope > .popup > .popup-body > .dropdown-menu")
        .ok()?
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
    dropdown.query_selector(":scope > .popup").ok()?
}

// The trigger is the popup's anchor: the child of the popup that isn't part of
// the popup itself.
fn trigger(dropdown: &Element) -> Option<Element> {
    dropdown
        .query_selector(":scope > .popup > :not(.popup-body):not(.popup-hover-bridge)")
        .ok()?
}

/// The items of a single menu level: submenu items live inside their own item,
/// so only direct children belong to `container`.
pub fn items(container: &Element) -> impl Iterator<Item = Element> {
    dom::correct::select_all_elements_from(container, ":scope > .dropdown-item")
}

fn enabled_items(container: &Element) -> impl Iterator<Item = Element> {
    items(container).filter(|item| !is_disabled(item))
}

pub fn is_checkbox(item: &Element) -> bool {
    item.get_attribute("role").as_deref() == Some("menuitemcheckbox")
}

pub fn submenu_of(item: &Element) -> Option<Element> {
    item.query_selector(":scope > .dropdown-submenu").ok()?
}

pub fn is_submenu_open(item: &Element) -> bool {
    item.class_list().contains("submenu-open")
}

pub fn item_label(item: &Element) -> String {
    item.get_attribute("data-label").unwrap_or_else(|| {
        // Only the item's own label: a submenu nests items carrying labels too.
        item.query_selector(":scope > .dropdown-item-label")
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
    for other in dom::correct::select_all_elements_from(dropdown, ".dropdown-item.active") {
        other.class_list().remove_1("active").ok();
        other.set_attribute("tabindex", "-1").ok();
    }

    if let Some(item) = item {
        item.class_list().add_1("active").ok();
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
    dropdown.query_selector(".dropdown-item.active").ok()?
}

/// The element of `dropdown` holding the focus, if it carries `class`.
fn focused_in(dropdown: &Element, class: &str) -> Option<Element> {
    dom::correct::document().active_element().filter(|focused| {
        focused.class_list().contains(class)
            && focused
                .closest(".dropdown")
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
    active_item(dropdown).or_else(|| focused_in(dropdown, "dropdown-item"))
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
            classes.contains("dropdown-menu") || classes.contains("dropdown-submenu")
        })
        .or_else(|| menu(dropdown))
}

//
// Context menu
//

/// The area the dropdown is open on as a context menu: it carries the
/// `context-menu-open` class meanwhile, which is also there for styling it.
pub fn context_area(dropdown: &Element) -> Option<Element> {
    let id = dropdown.id();
    if id.is_empty() {
        return None;
    }
    dom::correct::select_all_elements(CONTEXT_AREA_OPEN_SELECTOR)
        .find(|area| area.get_attribute(CONTEXT_MENU_ATTR).as_deref() == Some(id.as_str()))
}

fn unmark_context_area(dropdown: &Element) {
    if let Some(area) = context_area(dropdown) {
        area.class_list().remove_1(CONTEXT_MENU_OPEN).ok();
    }
}

/// Anchors the menu to the point of `context` and marks its area, or anchors it
/// back to the trigger: every opening sets it anew, so a point never outlives
/// the opening it was for.
fn set_context(dropdown: &Element, context: Option<&Context>) {
    unmark_context_area(dropdown);
    if let Some(host) = popup_host(dropdown) {
        popup::set_anchor_point(&host, context.map(|context| context.point));
    }
    if let Some(context) = context {
        context.area.class_list().add_1(CONTEXT_MENU_OPEN).ok();
    }
}

/// What gets the focus back when the menu closes: the area of a context menu,
/// the trigger otherwise. An area that is not focusable just doesn't take it.
fn focus_target(dropdown: &Element) -> Option<HtmlElement> {
    context_area(dropdown)
        .or_else(|| trigger(dropdown))
        .and_then(CastToHtmlElement::maybe_into_html)
}

/// The point a context menu asked for by `event` on `area` opens at, and whether
/// it is where the pointer is; otherwise it is the start corner under the area:
/// the event has no pointer in it — the menu key reports the focused element or
/// nothing at all.
fn context_point(event: &Event, area: &Element) -> ((f64, f64), bool) {
    let rect = area.get_bounding_client_rect();
    let pointer = event
        .dyn_ref::<MouseEvent>()
        .map(|mouse| (mouse.client_x(), mouse.client_y()))
        .filter(|(x, y)| (rect.left()..=rect.right()).contains(x) && (rect.top()..=rect.bottom()).contains(y));

    match pointer {
        Some(point) => (point, true),
        None => (
            (if is_rtl(area) { rect.right() } else { rect.left() }, rect.bottom()),
            false,
        ),
    }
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

    set_context(&dropdown, context.as_ref());
    dropdown.class_list().add_1("open").ok();
    if let Some(trigger) = trigger(&dropdown) {
        trigger.set_attribute("aria-expanded", "true").ok();
    }

    // Unhide the menu before activating the popup so the positioning logic
    // measures the real dimensions. A menu that is still fading out — the press
    // of the right button closes it, the context menu event opens it anew —
    // stops doing so.
    menu.class_list().remove_1("hide").ok();
    menu.remove_attribute("hidden").ok();
    if let Some(host) = popup_host(&dropdown) {
        popup::set_popup_active(&host, true);
    }

    focus_opened(&dropdown, &menu, by_pointer);

    animate_with_class(&menu, "show").await.ok();

    // Closed while it was fading in: it hasn't been shown.
    if is_open(&dropdown) {
        event::dispatch_custom(&dropdown, event::AFTER_SHOW, true, false, &JsValue::NULL).ok();
    }

    Some(())
}

/// Requests to close the menu. Dispatches a cancelable `wg-hide` carrying the
/// `source` element that triggered the request; when canceled the menu stays open.
async fn hide(dropdown: Element, source: Element) -> Option<()> {
    let menu = menu(&dropdown)?;
    if !is_open(&dropdown) {
        return None;
    }

    let detail = Object::new();
    detail.set("source", source);

    if !event::dispatch_custom(&dropdown, event::HIDE, true, true, detail.as_ref()).unwrap_or(true) {
        return None;
    }

    RELEASE_GUARD.set(false);
    cancel_aim();
    close_all_submenus(&dropdown);
    dropdown.class_list().remove_1("open").ok();
    unmark_context_area(&dropdown);
    set_active_item(&dropdown, None);
    if let Some(trigger) = trigger(&dropdown) {
        trigger.set_attribute("aria-expanded", "false").ok();
    }

    animate_with_class(&menu, "hide").await.ok();

    // A quick re-open may have started while the hide animation was running:
    // the menu hasn't been hidden then.
    if !is_open(&dropdown) {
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
            hide(dropdown, source).await;
        }
    });
}

/// Opens the dropdown as the context menu of `area` at `point` of the viewport;
/// one that is open already moves there. The area gets the `context-menu-open`
/// class while the menu is open, is reported as `detail.area` of `wg-select`,
/// and takes the focus back when the menu closes. The point is one of a
/// pointer: the menu takes the focus itself, and no item of it looks chosen.
pub fn open_context_menu(dropdown: &Element, area: &Element, point: (f64, f64)) {
    open_context(dropdown, area, point, true);
}

fn open_context(dropdown: &Element, area: &Element, point: (f64, f64), by_pointer: bool) {
    let dropdown = dropdown.clone();
    let context = Context {
        area: area.clone(),
        point,
    };
    spawn_local(async move {
        show(dropdown, Some(context), by_pointer).await;
    });
}

pub fn open_dropdowns() -> impl Iterator<Item = Element> {
    dom::correct::select_all_elements(".dropdown.open")
}

/// Closes every open dropdown that does not contain `target`.
pub fn close_dropdowns_outside(target: Option<&Element>) {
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
pub fn position_submenu(item: &Element, submenu: &Element) -> Option<()> {
    let rtl = is_rtl(item);
    let mut config = popup::PopupConfig::new(if rtl { SUBMENU_PLACEMENT_RTL } else { SUBMENU_PLACEMENT });
    config.rtl = rtl;
    config.skidding = SUBMENU_SKIDDING;
    config.flip = true;
    config.shift = true;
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
pub fn reposition_open_submenus() {
    let Ok(list_items) = dom::correct::document().query_selector_all(".dropdown-item.submenu-open") else {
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
pub async fn open_submenu(item: Element, focus_first: bool) -> Option<()> {
    let submenu = submenu_of(&item)?;
    if is_disabled(&item) {
        return None;
    }

    // Only one submenu of a level stays open at a time.
    if let Some(dropdown) = item.closest(".dropdown").ok().flatten() {
        close_submenus_outside(&dropdown, &item);
    }

    let opened_now = !is_submenu_open(&item);
    if opened_now {
        item.class_list().add_1("submenu-open").ok();
        item.set_attribute("aria-expanded", "true").ok();
        // A submenu that is still fading out stops doing so: its hide
        // animation would override the show one.
        submenu.class_list().remove_1("hide").ok();
        submenu.remove_attribute("hidden").ok();
        set_submenu_popover_open(&submenu, true);
        position_submenu(&item, &submenu);

        animate_with_class(&submenu, "show").await.ok();
    }

    // Closed while it was fading in, by itself or with a submenu it is nested
    // in: there is nothing to focus in it.
    if !is_submenu_open(&item) {
        return Some(());
    }

    // The keyboard may have moved into the submenu while it was fading in
    let dropdown = item.closest(".dropdown").ok()??;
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

pub async fn close_submenu(item: Element) -> Option<()> {
    let submenu = submenu_of(&item)?;
    if !is_submenu_open(&item) {
        return None;
    }

    // Nested submenus close from the inside out.
    for nested in dom::correct::select_all_elements_from(&submenu, ":scope > .dropdown-item.submenu-open") {
        close_submenu_now(&nested);
    }

    item.class_list().remove_1("submenu-open").ok();
    item.set_attribute("aria-expanded", "false").ok();

    // The keyboard was in the submenu: the item it is on is about to be hidden,
    // and the keys would go on moving along the hidden level. The keyboard
    // returns to the item of the submenu, as the key that leaves it does and
    // as `wa-dropdown-item` does when a pointer closes its submenu. The item
    // is marked only if the one the keyboard leaves was.
    if let Some(dropdown) = item.closest(".dropdown").ok().flatten()
        && let Some(current) = current_item(&dropdown)
        && submenu.contains(Some(&current))
    {
        if current.class_list().contains("active") {
            set_active_item(&dropdown, Some(&item));
        } else {
            focus_item(&dropdown, &item);
        }
    }

    animate_with_class(&submenu, "hide").await.ok();

    if !is_submenu_open(&item) {
        submenu.set_attribute("hidden", "").ok();
        set_submenu_popover_open(&submenu, false);
    }

    Some(())
}

/// Closes a submenu without animating it, for resetting stale state.
pub fn close_submenu_now(item: &Element) {
    let Some(submenu) = submenu_of(item) else {
        return;
    };

    for nested in dom::correct::select_all_elements_from(&submenu, ":scope > .dropdown-item.submenu-open") {
        close_submenu_now(&nested);
    }

    item.class_list().remove_1("submenu-open").ok();
    item.set_attribute("aria-expanded", "false").ok();
    submenu.class_list().remove_2("show", "hide").ok();
    submenu.set_attribute("hidden", "").ok();
    set_submenu_popover_open(&submenu, false);
}

pub fn close_all_submenus(dropdown: &Element) {
    for item in dom::correct::select_all_elements_from(dropdown, ".dropdown-item.submenu-open") {
        close_submenu_now(&item);
    }
}

/// Closes the open submenus that don't lead to `item`, so moving along a menu
/// level collapses the submenu of the item left behind.
pub fn close_submenus_outside(dropdown: &Element, item: &Element) {
    for open in dom::correct::select_all_elements_from(dropdown, ".dropdown-item.submenu-open") {
        if !open.contains(Some(item.as_ref())) {
            let open = open.clone();
            spawn_local(async move {
                close_submenu(open).await;
            });
        }
    }
}

/// The deepest open submenu item, i.e. the top of the submenu stack.
pub fn deepest_open_submenu(dropdown: &Element) -> Option<Element> {
    let items = dropdown.query_selector_all(".dropdown-item.submenu-open").ok()?;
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
    init.set_composed(bubbles);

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
    let link = item
        .query_selector(concatcp!(":scope > .", DROPDOWN_ITEM_LINK))
        .ok()??;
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
pub fn make_selection(dropdown: &Element, item: &Element, source: Option<&Event>) -> Option<()> {
    if is_disabled(item) {
        return None;
    }

    if is_checkbox(item) {
        let checked = !item.class_list().contains("checked");
        item.class_list().toggle_with_force("checked", checked).ok();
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

        let focus_target = focus_target(dropdown);
        set_dropdown_open(dropdown, false, item);
        if let Some(focus_target) = focus_target {
            focus_without_scroll(&focus_target);
        }
    }

    Some(())
}

//
// Event handlers
//

/// Activates the trigger, selects items and opens submenus.
pub fn handle_click(event: &Event) -> Option<()> {
    let target = event.target()?.maybe_into_element()?;
    let dropdown = target.closest(".dropdown").ok()??;

    if let Some(item) = target.closest(".dropdown-item").ok().flatten() {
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
    if target.closest(".dropdown-menu, .dropdown-submenu").ok()?.is_some() {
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

fn is_in_menu(target: &Element) -> bool {
    target
        .closest(".dropdown-menu, .dropdown-submenu")
        .ok()
        .flatten()
        .is_some()
}

/// The context menu area `target` is in and the dropdown it names. A menu is
/// not an area, even when its dropdown is rendered inside of one.
fn context_menu_of(target: &Element) -> Option<(Element, Element)> {
    if is_in_menu(target) {
        return None;
    }

    let area = target.closest(CONTEXT_AREA_SELECTOR).ok()??;
    let id = area.get_attribute(CONTEXT_MENU_ATTR)?;
    let dropdown = dom::correct::document()
        .get_element_by_id(&id)
        .filter(|dropdown| dropdown.class_list().contains("dropdown"))?;

    Some((area, dropdown))
}

/// Opens the dropdown of the context menu area the event is on, where the
/// pointer is, instead of the menu of the browser.
pub fn handle_contextmenu(event: &Event) -> Option<()> {
    // The browser reports the long press itself: nothing to time.
    cancel_long_press();

    let target = event.target()?.maybe_into_element()?;

    if is_in_menu(&target) {
        let dropdown = target.closest(".dropdown").ok()??;
        if context_area(&dropdown).is_some() {
            event.prevent_default();
        }
        return Some(());
    }

    let (area, dropdown) = context_menu_of(&target)?;

    event.prevent_default();
    RELEASE_GUARD.set(TOUCH_PRESS.get());
    let (point, by_pointer) = context_point(event, &area);
    open_context(&dropdown, &area, point, by_pointer);

    Some(())
}

/// Forgets the finger that is down: it has moved, has been lifted, or the
/// browser has reported its long press.
pub fn cancel_long_press() {
    if let Some(long_press) = LONG_PRESS.take() {
        dom::correct::window().clear_timeout_with_handle(long_press.timer);
    }
}

/// Times the long press of a finger that went down on a context menu area: the
/// menu opens where it is, unless the browser asks for it first.
fn start_long_press(pointer: &PointerEvent) -> Option<()> {
    if !pointer.is_primary() {
        return None;
    }

    let target = pointer.target()?.maybe_into_element()?;
    let (area, dropdown) = context_menu_of(&target)?;
    let point = (pointer.client_x(), pointer.client_y());

    let timer = dom::set_timeout(
        move || {
            LONG_PRESS.set(None);
            RELEASE_GUARD.set(true);
            open_context_menu(&dropdown, &area, point);
        },
        LONG_PRESS_MS,
    )
    .ok()?;
    LONG_PRESS.set(Some(LongPress { timer, point }));

    Some(())
}

/// Remembers what the press is of, and ends the wait for the finger of a long
/// press to be lifted: this is a press of its own. A finger starts its own long
/// press.
pub fn handle_pointerdown(event: &Event) -> Option<()> {
    RELEASE_GUARD.set(false);
    cancel_long_press();

    let pointer: &PointerEvent = event.dyn_ref()?;
    let is_touch = pointer.pointer_type() != "mouse";
    TOUCH_PRESS.set(is_touch);
    if is_touch {
        start_long_press(pointer);
    }

    Some(())
}

/// A finger that drifts away is not pressing long.
pub fn handle_pointermove(event: &Event) -> Option<()> {
    let long_press = LONG_PRESS.get()?;
    let pointer: &PointerEvent = event.dyn_ref()?;
    let (x, y) = long_press.point;

    if (pointer.client_x() - x).hypot(pointer.client_y() - y) > LONG_PRESS_SLOP {
        cancel_long_press();
    }

    Some(())
}

/// Drops the click of the finger lifted after the long press that opened a
/// context menu, on the menu or on its area: it has chosen nothing.
pub fn handle_release_click(event: &Event) -> Option<()> {
    if !RELEASE_GUARD.replace(false) {
        return None;
    }

    let target = event.target()?.maybe_into_element()?;
    let is_of_menu = open_dropdowns().any(|dropdown| {
        dropdown.contains(Some(&target)) || context_area(&dropdown).is_some_and(|area| area.contains(Some(&target)))
    });
    if is_of_menu {
        event.prevent_default();
        event.stop_propagation();
    }

    Some(())
}

/// Closes the dropdowns the pointer went down outside of.
pub fn handle_mousedown(event: &Event) -> Option<()> {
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
    let dropdown = item.closest(".dropdown").ok()??;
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

/// The open submenu hovering `item` would collapse: the one of another item of
/// its menu level.
fn submenu_left_behind(item: &Element) -> Option<Element> {
    let open = item
        .parent_element()?
        .query_selector(":scope > .dropdown-item.submenu-open")
        .ok()??;
    if open.is_same_node(Some(item)) {
        return None;
    }
    submenu_of(&open)
}

/// The side of the line through `a` and `b` the point `p` is on, by its sign.
fn side((px, py): (f64, f64), (ax, ay): (f64, f64), (bx, by): (f64, f64)) -> f64 {
    (px - bx) * (ay - by) - (ax - bx) * (py - by)
}

/// Tells whether a mouse that moved `from` one point `to` another over `item`
/// is on its way to the open submenu of a neighbour — the "safe triangle" of
/// `wa-dropdown`. A submenu opens beside its item, so the straight way to it
/// crosses the items next to its own, and hovering them would collapse the
/// submenu before the mouse gets there. The mouse is heading for the submenu
/// while it stays within the triangle between the point it comes from and the
/// near edge of the submenu.
///
/// The near edge is told by where the submenu has been placed, not by the text
/// direction: a submenu that didn't fit flips to the other side of its item.
fn is_aiming(item: &Element, from: (f64, f64), to: (f64, f64)) -> bool {
    let Some(submenu) = submenu_left_behind(item) else {
        return false;
    };

    let rect = submenu.get_bounding_client_rect();
    let on_left = submenu
        .get_attribute("data-placement")
        .is_some_and(|placement| placement.starts_with("left"));
    let edge = if on_left { rect.right() } else { rect.left() };

    heads_for_edge(
        from,
        to,
        edge,
        rect.top() - AIM_SLACK,
        rect.bottom() + AIM_SLACK,
        on_left,
    )
}

/// Tells whether the point `to` is within the triangle between the point
/// `from` and the vertical edge at `edge`, from `top` to `bottom`. `on_left`
/// tells that the edge is to the left of the mouse, not to the right.
fn heads_for_edge(from: (f64, f64), to: (f64, f64), edge: f64, top: f64, bottom: f64, on_left: bool) -> bool {
    // Heading away from the edge, or beyond it already
    if (on_left && (to.0 >= from.0 || from.0 <= edge)) || (!on_left && (to.0 <= from.0 || from.0 >= edge)) {
        return false;
    }

    let (top, bottom) = ((edge, top), (edge, bottom));
    let sides = [side(to, from, top), side(to, top, bottom), side(to, bottom, from)];
    let negative = sides.iter().any(|side| *side < 0.0);
    let positive = sides.iter().any(|side| *side > 0.0);

    !(negative && positive)
}

/// Drops the pending hover of an item crossed on the way to a submenu.
fn cancel_aim() {
    if let Some(timer) = AIM_TIMER.take() {
        dom::correct::window().clear_timeout_with_handle(timer);
    }
}

/// Puts the hover of `item` off: the mouse is crossing it on its way to a
/// submenu. It is hovered after all if the mouse is still over it when the
/// time is up — the hover is checked then, not now, so a mouse that left and
/// came back in the meantime changes nothing.
fn defer_hover(item: &Element) {
    cancel_aim();

    let item = item.clone();
    let timer = dom::set_timeout(
        move || {
            AIM_TIMER.set(None);
            if item.matches(":hover").unwrap_or(false) {
                hover_item(&item);
            }
        },
        AIM_DELAY,
    );
    AIM_TIMER.set(timer.ok());
}

fn mouse_point(event: &Event) -> Option<(f64, f64)> {
    let mouse: &MouseEvent = event.dyn_ref()?;
    Some((mouse.client_x(), mouse.client_y()))
}

/// Hovers the item the mouse has come over, unless it is only crossing it on
/// its way to an open submenu.
pub fn handle_mouseover(event: &Event) -> Option<()> {
    let target = event.target()?.maybe_into_element()?;
    let item = target.closest(".dropdown-item").ok()??;

    let aiming = TRAIL
        .get()
        .zip(mouse_point(event))
        .is_some_and(|((from, _), to)| is_aiming(&item, from, to));

    if aiming {
        defer_hover(&item);
    } else {
        cancel_aim();
        hover_item(&item);
    }

    Some(())
}

/// Follows the mouse, and tells when it stops heading for a submenu: the item
/// it was crossing is hovered at once then, without waiting.
pub fn handle_mousemove(event: &Event) -> Option<()> {
    let to = mouse_point(event)?;
    let from = match TRAIL.get() {
        Some((older, newer)) => {
            if (to.0 - newer.0).hypot(to.1 - newer.1) >= AIM_STEP {
                TRAIL.set(Some((newer, to)));
            }
            Some(older)
        },
        None => {
            TRAIL.set(Some((to, to)));
            None
        },
    };

    AIM_TIMER.get()?;

    let item = event
        .target()
        .and_then(|target| target.maybe_into_element())
        .and_then(|target| target.closest(".dropdown-item").ok().flatten());
    let Some(item) = item else {
        // The mouse has left the items: there is nothing to hover
        cancel_aim();
        return Some(());
    };

    if from.is_some_and(|from| is_aiming(&item, from, to)) {
        // Still on its way: the wait starts anew
        defer_hover(&item);
    } else {
        cancel_aim();
        hover_item(&item);
    }

    Some(())
}

pub fn handle_keydown(event: &Event) -> Option<()> {
    let keyboard: &KeyboardEvent = event.dyn_ref()?;

    // The top-most open dropdown owns the keyboard.
    let dropdown = open_dropdowns().last()?;
    let key = keyboard.key();

    // Escape collapses the deepest submenu, or closes the dropdown
    if key == "Escape" {
        event.prevent_default();
        event.stop_propagation();

        if let Some(item) = deepest_open_submenu(&dropdown) {
            set_active_item(&dropdown, Some(&item));
            spawn_local(async move {
                close_submenu(item).await;
            });
        } else {
            let focus_target = focus_target(&dropdown);
            set_dropdown_open(&dropdown, false, &dropdown.clone());
            if let Some(focus_target) = focus_target {
                focus_without_scroll(&focus_target);
            }
        }
        return Some(());
    }

    if key == "Tab" {
        set_dropdown_open(&dropdown, false, &dropdown.clone());
        return Some(());
    }

    let menu = current_menu(&dropdown)?;
    let items: Vec<_> = enabled_items(&menu).collect();
    let active = current_item(&dropdown);

    // Submenus open towards the end side, so the arrows swap in right-to-left
    let (enter_key, leave_key) = if is_rtl(&dropdown) {
        ("ArrowLeft", "ArrowRight")
    } else {
        ("ArrowRight", "ArrowLeft")
    };

    // Navigate the current menu level
    if matches!(key.as_str(), "ArrowUp" | "ArrowDown" | "Home" | "End") {
        event.prevent_default();
        event.stop_propagation();

        if items.is_empty() {
            return Some(());
        }

        let current_index = active
            .as_ref()
            .and_then(|active| items.iter().position(|item| item.is_same_node(Some(active))));
        let last = items.len() - 1;
        let new_index = match key.as_str() {
            "ArrowDown" => current_index.map_or(0, |index| if index >= last { 0 } else { index + 1 }),
            "ArrowUp" => current_index.map_or(last, |index| if index == 0 { last } else { index - 1 }),
            "Home" => 0,
            _ => last,
        };
        let item = items.get(new_index);
        set_active_item(&dropdown, item);
        if let Some(item) = item {
            close_submenus_outside(&dropdown, item);
        }
        return Some(());
    }

    // Enter the submenu of the active item
    if key == enter_key {
        if let Some(active) = active.filter(|active| submenu_of(active).is_some()) {
            event.prevent_default();
            event.stop_propagation();
            spawn_local(async move {
                open_submenu(active, true).await;
            });
        }
        return Some(());
    }

    // Leave the current submenu, returning to the item that owns it
    if key == leave_key {
        if menu.class_list().contains("dropdown-submenu")
            && let Some(item) = menu.parent_element()
        {
            event.prevent_default();
            event.stop_propagation();
            set_active_item(&dropdown, Some(&item));
            spawn_local(async move {
                close_submenu(item).await;
            });
        }
        return Some(());
    }

    // Activate the active item; space also feeds the type-to-select buffer
    if key == "Enter" || (key == " " && typeahead_buffer(&dropdown).is_empty()) {
        event.prevent_default();
        event.stop_propagation();

        if let Some(active) = active {
            if submenu_of(&active).is_some() {
                spawn_local(async move {
                    open_submenu(active, true).await;
                });
            } else if let Some(click) = click_as(Some(event), true) {
                // A click, as of a pointer: it selects the item (`handle_click`), and whatever
                // else listens to clicks on the item — htmx, a link in it — hears of it too.
                // It carries the modifier keys of the key press, for the link of the item.
                active.dispatch_event(&click).ok();
            } else {
                make_selection(&dropdown, &active, Some(event));
            }
        }
        return Some(());
    }

    // All other "printable" keys trigger type to select
    if let Some(key) = TypeaheadKey::new(&key) {
        // Don't block important key combos like CMD+R
        if keyboard.meta_key() || keyboard.ctrl_key() || keyboard.alt_key() {
            return Some(());
        }

        event.prevent_default();
        event.stop_propagation();

        let buffer = update_typeahead_buffer(&dropdown, key);

        for item in &items {
            if item_label(item).to_lowercase().starts_with(&buffer) {
                set_active_item(&dropdown, Some(item));
                close_submenus_outside(&dropdown, item);
                break;
            }
        }
    }

    Some(())
}

//
// Initialization
//

/// Aligns the items of a menu level with each other: when one of them is
/// checkable or opens a submenu, the others reserve the same space. This is
/// what `wa-dropdown` does with its `checkbox-adjacent`/`submenu-adjacent`
/// properties when the items are slotted in.
fn sync_adjacent_items(container: &Element) {
    let items: Vec<_> = items(container).collect();
    let has_checkbox = items.iter().any(is_checkbox);
    let has_submenu = items.iter().any(|item| submenu_of(item).is_some());

    for item in &items {
        item.class_list()
            .toggle_with_force("checkbox-adjacent", has_checkbox)
            .ok();
        item.class_list()
            .toggle_with_force("submenu-adjacent", has_submenu)
            .ok();

        if let Some(submenu) = submenu_of(item) {
            sync_adjacent_items(&submenu);
        }
    }
}

/// Synchronizes every `.dropdown` on the page with its markup state: resets a
/// stale open menu, prepares the trigger, aligns the items, and opens the
/// dropdowns rendered with `data-open`. Run it after every render.
pub fn init_dropdowns() {
    let Ok(dropdowns) = dom::correct::document().query_selector_all(".dropdown") else {
        return;
    };

    // No menu is open after a render, so no area has one.
    for area in dom::correct::select_all_elements(CONTEXT_AREA_OPEN_SELECTOR) {
        area.class_list().remove_1(CONTEXT_MENU_OPEN).ok();
    }

    for dropdown in dom::elements(dropdowns) {
        dropdown.class_list().remove_1("open").ok();
        close_all_submenus(&dropdown);

        if let Some(menu) = menu(&dropdown) {
            menu.class_list().remove_2("show", "hide").ok();
            menu.set_attribute("hidden", "").ok();
            sync_adjacent_items(&menu);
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
            set_dropdown_open(&dropdown, true, &dropdown.clone());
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
    document.add_steady_event_listener("mouseover", |event| {
        handle_mouseover(&event);
    });
    document.add_steady_event_listener("mousemove", |event| {
        handle_mousemove(&event);
    });
    document.add_steady_event_listener("keydown", |event| {
        RELEASE_GUARD.set(false);
        // The keyboard takes the menu over from a mouse that was crossing it
        cancel_aim();
        handle_keydown(&event);
    });
    document.add_steady_event_listener("contextmenu", |event| {
        handle_contextmenu(&event);
    });

    // Before anything on the page hears of the press or of the click.
    let capture = AddEventListenerOptions::new();
    capture.set_capture(true);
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
            reposition_open_submenus();
        },
        &options,
    );
    window.add_steady_event_listener("resize", |_| {
        reposition_open_submenus();
    });
}

#[cfg(test)]
mod tests {
    use super::heads_for_edge;

    // A submenu to the right: its near edge at x = 200, from y = 100 to y = 300
    fn right(from: (f64, f64), to: (f64, f64)) -> bool {
        heads_for_edge(from, to, 200.0, 100.0, 300.0, false)
    }

    // The same submenu flipped to the left of a menu: its near edge at x = 0
    fn left(from: (f64, f64), to: (f64, f64)) -> bool {
        heads_for_edge(from, to, 0.0, 100.0, 300.0, true)
    }

    #[test]
    fn straight_and_diagonal_ways_to_the_submenu() {
        assert!(right((100.0, 110.0), (110.0, 110.0)));
        // Down across the items below, towards the bottom of the submenu
        assert!(right((100.0, 110.0), (110.0, 125.0)));
        assert!(right((100.0, 110.0), (150.0, 200.0)));
        // Up towards its top
        assert!(right((100.0, 250.0), (110.0, 240.0)));
    }

    #[test]
    fn moving_along_the_menu_is_not_aiming() {
        // Straight down, and down with a drift too small to reach the submenu
        assert!(!right((100.0, 110.0), (100.0, 130.0)));
        assert!(!right((100.0, 110.0), (102.0, 140.0)));
        // Away from the submenu
        assert!(!right((100.0, 110.0), (90.0, 115.0)));
        // Steeper than the way to its bottom corner
        assert!(!right((100.0, 290.0), (110.0, 320.0)));
    }

    #[test]
    fn beyond_the_edge_is_not_aiming() {
        assert!(!right((210.0, 150.0), (220.0, 150.0)));
        assert!(!left((-10.0, 150.0), (-20.0, 150.0)));
    }

    #[test]
    fn flipped_submenu_is_aimed_at_leftwards() {
        assert!(left((100.0, 110.0), (90.0, 125.0)));
        assert!(left((100.0, 110.0), (50.0, 200.0)));
        assert!(!left((100.0, 110.0), (110.0, 125.0)));
        assert!(!left((100.0, 110.0), (100.0, 130.0)));
        // A move towards the right is not a way to a submenu on the left,
        // whatever the direction of the text
        assert!(!right((100.0, 110.0), (90.0, 125.0)));
    }
}
