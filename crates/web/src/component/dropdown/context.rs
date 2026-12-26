//! The context menu side of a `Dropdown`: an element carrying
//! `data-context-menu="<dropdown id>"` is an area that opens the dropdown where
//! the pointer is on `contextmenu` — the right button, a long press, the menu
//! key. A long press is also timed here, for the engines that report none
//! (WebKit on iOS): whichever comes first opens the menu.

use std::cell::Cell;

use const_format::concatcp;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::spawn_local;
use wasm_dom as dom;
use wasm_dom::correct::access::{CastToElement, CastToHtmlElement};
use web_sys::{Element, Event, HtmlElement, MouseEvent, PointerEvent};
use wingy_hypertext::class::{CONTEXT_MENU_OPEN, DROPDOWN};
use wingy_hypertext::component::dropdown::CONTEXT_MENU_ATTR;

use super::{DROPDOWN_SELECTOR, MENU_LEVEL_SELECTOR, Point, open_dropdowns, popup_host, show, trigger};
use crate::helper::popup;
use crate::util::direction::is_rtl;

thread_local! {
    static LONG_PRESS: Cell<Option<LongPress>> = const { Cell::new(None) };

    /// Whether the last press was not of a mouse: a finger or a pen, whose long
    /// press is what asks for a context menu.
    static TOUCH_PRESS: Cell<bool> = const { Cell::new(false) };

    /// Set while the finger that opened a context menu by a long press is still
    /// down. Lifting it is not a choice: until the next press or key, a click on
    /// the menu or on its area is dropped and the menu is not closed as if the
    /// press were outside of it.
    pub(super) static RELEASE_GUARD: Cell<bool> = const { Cell::new(false) };
}

const CONTEXT_AREA_SELECTOR: &str = concatcp!('[', CONTEXT_MENU_ATTR, ']');
pub(super) const CONTEXT_AREA_OPEN_SELECTOR: &str = concatcp!('.', CONTEXT_MENU_OPEN);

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
    point: Point,
}

/// What a dropdown is opened by as a context menu: the area it was asked for on
/// and the point of the viewport to open at.
pub(super) struct Context {
    area: Element,
    point: Point,
}

/// The area the dropdown is open on as a context menu: it carries the
/// `context-menu-open` class meanwhile, which is also there for styling it.
pub(super) fn context_area(dropdown: &Element) -> Option<Element> {
    let id = dropdown.id();
    if id.is_empty() {
        return None;
    }
    dom::correct::select_all_elements(CONTEXT_AREA_OPEN_SELECTOR)
        .find(|area| area.get_attribute(CONTEXT_MENU_ATTR).as_deref() == Some(id.as_str()))
}

pub(super) fn unmark_context_area(dropdown: &Element) {
    if let Some(area) = context_area(dropdown) {
        area.class_list().remove_1(CONTEXT_MENU_OPEN).ok();
    }
}

/// Anchors the menu to the point of `context` and marks its area, or anchors it
/// back to the trigger: every opening sets it anew, so a point never outlives
/// the opening it was for.
pub(super) fn set_context(dropdown: &Element, context: Option<&Context>) {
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
pub(super) fn focus_target(dropdown: &Element) -> Option<HtmlElement> {
    context_area(dropdown)
        .or_else(|| trigger(dropdown))
        .and_then(CastToHtmlElement::maybe_into_html)
}

/// The point a context menu asked for by `event` on `area` opens at, and whether
/// it is where the pointer is; otherwise it is the start corner under the area:
/// the event has no pointer in it — the menu key reports the focused element or
/// nothing at all.
fn context_point(event: &Event, area: &Element) -> (Point, bool) {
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

/// Opens the dropdown as the context menu of `area` at `point` of the viewport;
/// one that is open already moves there. The area gets the `context-menu-open`
/// class while the menu is open, is reported as `detail.area` of `wg-select`,
/// and takes the focus back when the menu closes. The point is one of a
/// pointer: the menu takes the focus itself, and no item of it looks chosen.
pub fn open_context_menu(dropdown: &Element, area: &Element, point: Point) {
    open_context(dropdown, area, point, true);
}

fn open_context(dropdown: &Element, area: &Element, point: Point, by_pointer: bool) {
    let dropdown = dropdown.clone();
    let context = Context {
        area: area.clone(),
        point,
    };
    spawn_local(async move {
        show(dropdown, Some(context), by_pointer).await;
    });
}

fn is_in_menu(target: &Element) -> bool {
    target.closest(MENU_LEVEL_SELECTOR).ok().flatten().is_some()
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
        .filter(|dropdown| dropdown.class_list().contains(DROPDOWN))?;

    Some((area, dropdown))
}

/// Opens the dropdown of the context menu area the event is on, where the
/// pointer is, instead of the menu of the browser.
pub(super) fn handle_contextmenu(event: &Event) -> Option<()> {
    // The browser reports the long press itself: nothing to time.
    cancel_long_press();

    let target = event.target()?.maybe_into_element()?;

    if is_in_menu(&target) {
        let dropdown = target.closest(DROPDOWN_SELECTOR).ok()??;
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
pub(super) fn cancel_long_press() {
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
pub(super) fn handle_pointerdown(event: &Event) -> Option<()> {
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
pub(super) fn handle_pointermove(event: &Event) -> Option<()> {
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
pub(super) fn handle_release_click(event: &Event) -> Option<()> {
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
