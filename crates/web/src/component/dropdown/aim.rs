//! The way of a mouse to an open submenu — the "safe triangle" of
//! `wa-dropdown`. A submenu opens beside its item, so the straight way to it
//! crosses the items next to its own, and hovering them would collapse the
//! submenu before the mouse gets there. While the mouse is heading for the
//! submenu, the hover of the items it crosses is put off.

use std::cell::Cell;

use wasm_bindgen::JsCast;
use wasm_dom as dom;
use wasm_dom::correct::access::CastToElement;
use web_sys::{Element, Event, PointerEvent};

use super::{ITEM_SELECTOR, OWN_OPEN_SUBMENU_ITEM_SELECTOR, Point, any_open, hover_item, submenu_of};

thread_local! {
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

/// The open submenu hovering `item` would collapse: the one of another item of
/// its menu level.
fn submenu_left_behind(item: &Element) -> Option<Element> {
    let open = item
        .parent_element()?
        .query_selector(OWN_OPEN_SUBMENU_ITEM_SELECTOR)
        .ok()??;
    if open.is_same_node(Some(item)) {
        return None;
    }
    submenu_of(&open)
}

/// The side of the line through `a` and `b` the point `p` is on, by its sign.
fn side((px, py): Point, (ax, ay): Point, (bx, by): Point) -> f64 {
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
fn is_aiming(item: &Element, from: Point, to: Point) -> bool {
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
fn heads_for_edge(from: Point, to: Point, edge: f64, top: f64, bottom: f64, on_left: bool) -> bool {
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
pub(super) fn cancel_aim() {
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

/// Where the mouse of a pointer event is. A finger or a pen is not a mouse:
/// it hovers nothing on its way, and the tap it ends with is a click. Opening
/// a submenu under it before that click would let the click land on the
/// submenu, where it overlaps its item.
fn mouse_point(event: &Event) -> Option<Point> {
    let pointer: &PointerEvent = event.dyn_ref()?;
    (pointer.pointer_type() == "mouse").then(|| (pointer.client_x(), pointer.client_y()))
}

/// Hovers the item the mouse has come over, unless it is only crossing it on
/// its way to an open submenu. A finger or a pen hovers nothing: it opens a
/// submenu with its tap.
pub(super) fn handle_mouse_over(event: &Event) -> Option<()> {
    if !any_open() {
        return None;
    }

    let to = mouse_point(event)?;
    let target = event.target()?.maybe_into_element()?;
    let item = target.closest(ITEM_SELECTOR).ok()??;

    let aiming = TRAIL.get().is_some_and(|(from, _)| is_aiming(&item, from, to));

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
pub(super) fn handle_mouse_move(event: &Event) -> Option<()> {
    if !any_open() {
        // Where the mouse was before a menu opened tells nothing of its way in it
        TRAIL.set(None);
        return None;
    }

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
        .and_then(|target| target.closest(ITEM_SELECTOR).ok().flatten());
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
