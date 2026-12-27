//! A popup positioning behavior: a floating-ui subset (offset, flip with
//! best-fit fallback, shift, size syncing, auto-size, arrow) plus
//! repositioning on scroll and resize. The configuration is read
//! from `data-*` attributes on the `.popup` host element rendered by
//! `wingy_hypertext::helper::popup`, and the positioned container is the
//! `.popup-body` child (`position: fixed`, so all math is in viewport
//! coordinates).
//!
//! The anchor is either the element `data-anchor` points at or the child of the
//! host that is not a part of the popup itself — `.popup-body` and
//! `.popup-hover-bridge` are. A popup can also be anchored to a point instead
//! ([`set_anchor_point`]), which is how a context menu opens where the pointer
//! is.
//!
//! Like floating-ui, the `start`/`end` alignments, the skidding and the
//! `start`/`end` arrow placements of the `top`/`bottom` placements follow the
//! text direction of the popup: in right-to-left they are mirrored.

use std::borrow::Cow;

use wasm_bindgen::JsValue;
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::access::{CastToElement, CastToHtmlElement};
use web_sys::{AddEventListenerOptions, Element, HtmlElement};

use crate::util::direction::{is_rtl, observe_direction_changes};

/// Marks a popup positioned in viewport coordinates, for browsers without
/// popover support; the stylesheet makes it `position: fixed`.
const FIXED_STRATEGY: &str = "fixed-strategy";

/// The point a popup is anchored to instead of an element, as `x,y` in document
/// coordinates.
const ANCHOR_POINT: &str = "data-anchor-point";

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Side {
    Top,
    Bottom,
    Left,
    Right,
}

impl Side {
    fn opposite(self) -> Self {
        match self {
            Self::Top => Self::Bottom,
            Self::Bottom => Self::Top,
            Self::Left => Self::Right,
            Self::Right => Self::Left,
        }
    }

    fn is_vertical(self) -> bool {
        matches!(self, Self::Top | Self::Bottom)
    }

    fn as_str(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
}

#[derive(Copy, Clone, PartialEq, Eq)]
pub enum Align {
    Start,
    Center,
    End,
}

struct Rect {
    x: f64,
    y: f64,
    width: f64,
    height: f64,
}

impl Rect {
    fn from_element(element: &Element) -> Self {
        let rect = element.get_bounding_client_rect();
        Self {
            x: rect.x(),
            y: rect.y(),
            width: rect.width(),
            height: rect.height(),
        }
    }

    fn right(&self) -> f64 {
        self.x + self.width
    }

    fn bottom(&self) -> f64 {
        self.y + self.height
    }

    /// The empty rectangle at a point: the anchor of a popup opened at the pointer.
    fn at_point((x, y): (f64, f64)) -> Self {
        Self {
            x,
            y,
            width: 0.0,
            height: 0.0,
        }
    }

    fn center_x(&self) -> f64 {
        self.x + self.width / 2.0
    }

    fn center_y(&self) -> f64 {
        self.y + self.height / 2.0
    }
}

/// The positioning options of a popup, mirroring the `data-*` attributes of the
/// `.popup` host element. [`PopupConfig::new`] builds the options for a
/// placement with everything else turned off, so other components (like the
/// dropdown's submenus) can position elements without a `.popup` host.
pub struct PopupConfig {
    pub side: Side,
    pub align: Align,
    pub distance: f64,
    pub skidding: f64,
    pub flip: bool,
    pub flip_padding: f64,
    pub shift: bool,
    /// Shifts the popup along the main axis too, over its anchor if it has to:
    /// for a popup that must stay in view even where neither side of the
    /// anchor has room for it — a submenu on a narrow screen.
    pub shift_main: bool,
    pub shift_padding: f64,
    pub sync: Option<String>,
    pub auto_size: Option<String>,
    pub auto_size_padding: f64,
    pub arrow_placement: String,
    pub arrow_padding: f64,
    /// Mirrors the cross axis of the `top`/`bottom` placements for right-to-left.
    pub rtl: bool,
}

impl PopupConfig {
    pub fn new(placement: &str) -> Self {
        let (side, align) = parse_placement(placement);
        Self {
            side,
            align,
            distance: 0.0,
            skidding: 0.0,
            flip: false,
            flip_padding: 0.0,
            shift: false,
            shift_main: false,
            shift_padding: 0.0,
            sync: None,
            auto_size: None,
            auto_size_padding: 0.0,
            arrow_placement: String::new(),
            arrow_padding: 0.0,
            rtl: false,
        }
    }
}

fn parse_placement(placement: &str) -> (Side, Align) {
    let (side, align) = placement.split_once('-').unwrap_or((placement, ""));
    let side = match side {
        "bottom" => Side::Bottom,
        "left" => Side::Left,
        "right" => Side::Right,
        _ => Side::Top,
    };
    let align = match align {
        "start" => Align::Start,
        "end" => Align::End,
        _ => Align::Center,
    };
    (side, align)
}

pub fn placement_str(side: Side, align: Align) -> Cow<'static, str> {
    match align {
        Align::Start => Cow::Owned(format!("{}-start", side.as_str())),
        Align::End => Cow::Owned(format!("{}-end", side.as_str())),
        Align::Center => Cow::Borrowed(side.as_str()),
    }
}

fn number_attr(host: &Element, name: &str, default: f64) -> f64 {
    host.get_attribute(name)
        .and_then(|value| value.parse().ok())
        .unwrap_or(default)
}

fn read_config(host: &Element) -> PopupConfig {
    let placement = host.get_attribute("data-placement").unwrap_or_default();
    let (side, align) = parse_placement(&placement);

    PopupConfig {
        side,
        align,
        distance: number_attr(host, "data-distance", 0.0),
        skidding: number_attr(host, "data-skidding", 0.0),
        flip: host.has_attribute("data-flip"),
        flip_padding: number_attr(host, "data-flip-padding", 0.0),
        shift: host.has_attribute("data-shift"),
        shift_main: false,
        shift_padding: number_attr(host, "data-shift-padding", 0.0),
        sync: host.get_attribute("data-sync"),
        auto_size: host.get_attribute("data-auto-size"),
        auto_size_padding: number_attr(host, "data-auto-size-padding", 0.0),
        arrow_placement: host
            .get_attribute("data-arrow-placement")
            .unwrap_or_else(|| "anchor".to_string()),
        arrow_padding: number_attr(host, "data-arrow-padding", 10.0),
        rtl: is_rtl(host),
    }
}

fn popup_body(host: &Element) -> Option<HtmlElement> {
    host.query_selector(":scope > .popup-body").ok()??.maybe_into_html()
}

/// The anchor is either an external element referenced by id (`data-anchor`)
/// or the first child of the host that isn't a part of the popup itself.
fn anchor_element(host: &Element) -> Option<Element> {
    if let Some(id) = host.get_attribute("data-anchor") {
        return dom::existing::document().get_element_by_id(&id);
    }
    host.query_selector(":scope > :not(.popup-body):not(.popup-hover-bridge)")
        .ok()?
}

/// Anchors the popup to a point of the viewport instead of its anchor element,
/// or back to the element with `None`. The point is kept on the host in
/// document coordinates (`data-anchor-point`), so the popup stays at the same
/// place of the page while it scrolls, the way an element anchor does.
///
/// A point has no size, so the distance and the skidding of the popup don't
/// apply to it: the popup starts exactly at the point.
pub fn set_anchor_point(host: &Element, point: Option<(f64, f64)>) {
    match point {
        Some((x, y)) => {
            let (scroll_x, scroll_y) = scroll_offsets();
            host.set_attribute(ANCHOR_POINT, &format!("{},{}", x + scroll_x, y + scroll_y))
                .ok();
        },
        None => {
            host.remove_attribute(ANCHOR_POINT).ok();
        },
    }
}

/// The point the popup is anchored to, in viewport coordinates.
fn anchor_point(host: &Element) -> Option<(f64, f64)> {
    let point = host.get_attribute(ANCHOR_POINT)?;
    let (x, y) = point.split_once(',')?;
    let (scroll_x, scroll_y) = scroll_offsets();
    Some((x.parse::<f64>().ok()? - scroll_x, y.parse::<f64>().ok()? - scroll_y))
}

/// Whether the browser supports the popover API. The popup bodies are manual
/// popovers, and a shown popover is laid out against the initial containing
/// block whatever its ancestors are, so it can be positioned in document
/// coordinates — and then the browser scrolls it along with the page, instead
/// of a `scroll` listener having to move it a frame late (floating-ui calls
/// this the `absolute` strategy, and Web Awesome uses it for the same reason).
fn supports_popover(element: &HtmlElement) -> bool {
    js_sys::Reflect::has(element.as_ref(), &JsValue::from_str("popover")).unwrap_or(false)
}

/// The scroll offsets to turn viewport coordinates into document ones.
fn scroll_offsets() -> (f64, f64) {
    let window = dom::existing::window();
    (window.scroll_x().unwrap_or(0.0), window.scroll_y().unwrap_or(0.0))
}

/// The size of the area a `position: fixed` element is laid out in: the
/// viewport without the scrollbars, which is what the `right` and `bottom`
/// offsets are measured against (`window.inner_*` counts the scrollbars in).
fn viewport_size() -> (f64, f64) {
    let root = dom::existing::document_element();
    (root.client_width() as f64, root.client_height() as f64)
}

/// The free space between the anchor's `side` edge and the viewport.
fn side_space(side: Side, anchor: &Rect, viewport: (f64, f64)) -> f64 {
    match side {
        Side::Top => anchor.y,
        Side::Bottom => viewport.1 - anchor.bottom(),
        Side::Left => anchor.x,
        Side::Right => viewport.0 - anchor.right(),
    }
}

fn host_style(host: &Element) -> Option<web_sys::CssStyleDeclaration> {
    host.maybe_as_html().map(|html| html.style())
}

/// Forces the popup to recalculate and reposition itself.
pub fn reposition(host: &Element) -> Option<()> {
    let mut config = read_config(host);
    let popup = popup_body(host)?;

    let anchor_rect = match anchor_point(host) {
        Some(point) => {
            config.distance = 0.0;
            config.skidding = 0.0;
            Rect::at_point(point)
        },
        None => Rect::from_element(&anchor_element(host)?),
    };

    let (side, align) = place_at(&anchor_rect, &popup, &config, host)?;

    host.set_attribute("data-current-placement", &placement_str(side, align))
        .ok();

    // The arrow is aligned against the popup's final position
    let popup_rect = Rect::from_element(&popup);
    position_arrow(&config, &popup, &anchor_rect, side, popup_rect.x, popup_rect.y);
    update_hover_bridge(host, &anchor_rect, &popup, side);

    Some(())
}

/// Positions the `position: fixed` element `popup` next to `anchor` following
/// `config`, and returns the resolved placement. The
/// `--auto-size-available-width/height` custom properties are exposed on
/// `size_host` (the `.popup` host for a popup, the floating element itself
/// otherwise).
pub fn place(
    anchor: &Element,
    popup: &HtmlElement,
    config: &PopupConfig,
    size_host: &Element,
) -> Option<(Side, Align)> {
    place_at(&Rect::from_element(anchor), popup, config, size_host)
}

/// Moves the start of a span of `size` back into a viewport of
/// `viewport_size`, `padding` away from its edges. A span that is too long to
/// fit keeps its start in view, and overflows at its end.
fn shift_into_view(start: f64, size: f64, viewport_size: f64, padding: f64) -> f64 {
    start.min(viewport_size - size - padding).max(padding)
}

fn place_at(
    anchor_rect: &Rect,
    popup: &HtmlElement,
    config: &PopupConfig,
    size_host: &Element,
) -> Option<(Side, Align)> {
    let viewport = viewport_size();

    // Sync the popup's dimensions to the anchor first, so all further
    // measurements see the final size.
    let sync = config.sync.as_deref().unwrap_or("");
    if sync == "width" || sync == "both" {
        popup
            .style()
            .set_property("width", &format!("{}px", anchor_rect.width))
            .ok();
    } else {
        popup.style().remove_property("width").ok();
    }
    if sync == "height" || sync == "both" {
        popup
            .style()
            .set_property("height", &format!("{}px", anchor_rect.height))
            .ok();
    } else {
        popup.style().remove_property("height").ok();
    }

    // Flip to the opposite side when the preferred one can't fit the popup;
    // when neither fits, use the side with the most space (best-fit).
    let mut side = config.side;
    if config.flip {
        let main_size = |side: Side| {
            if side.is_vertical() {
                popup.offset_height() as f64
            } else {
                popup.offset_width() as f64
            }
        };
        let fits = |side: Side| {
            side_space(side, anchor_rect, viewport) >= main_size(side) + config.distance + config.flip_padding
        };

        if !fits(side) {
            let opposite = side.opposite();
            if fits(opposite) || side_space(opposite, anchor_rect, viewport) > side_space(side, anchor_rect, viewport) {
                side = opposite;
            }
        }
    }

    // Expose the available space so auto-sized popups can adhere to it,
    // then re-measure: the `--auto-size-available-*` variables cap the
    // popup's max width/height in CSS. The space of a side is measured from the
    // anchor, so it exceeds the viewport once the anchor is scrolled out of it;
    // the viewport (minus the padding on both ends) is the real limit, as in the
    // clipping rect floating-ui measures against.
    let style = host_style(size_host)?;
    let auto_size = config.auto_size.as_deref().unwrap_or("");
    let padding = config.auto_size_padding;
    if auto_size == "vertical" || auto_size == "both" {
        let available = match side {
            Side::Top | Side::Bottom => side_space(side, anchor_rect, viewport) - config.distance - padding,
            _ => viewport.1 - 2.0 * padding,
        }
        .min(viewport.1 - 2.0 * padding);
        style
            .set_property("--auto-size-available-height", &format!("{}px", available.max(0.0)))
            .ok();
    } else {
        style.remove_property("--auto-size-available-height").ok();
    }
    if auto_size == "horizontal" || auto_size == "both" {
        let available = match side {
            Side::Left | Side::Right => side_space(side, anchor_rect, viewport) - config.distance - padding,
            _ => viewport.0 - 2.0 * padding,
        }
        .min(viewport.0 - 2.0 * padding);
        style
            .set_property("--auto-size-available-width", &format!("{}px", available.max(0.0)))
            .ok();
    } else {
        style.remove_property("--auto-size-available-width").ok();
    }

    let popup_width = popup.offset_width() as f64;
    let popup_height = popup.offset_height() as f64;

    // The main axis is pinned by the edge facing the anchor, so that edge stays
    // put whatever the popup measures: `offset_width`/`offset_height` are whole
    // pixels, and deriving the near edge from the far one plus a rounded size
    // makes it jump by a pixel while an auto-sized popup is resized on scroll.
    // The far edge is the one that follows the size, as in floating-ui.
    let (main_property, main) = match side {
        Side::Top => ("bottom", viewport.1 - (anchor_rect.y - config.distance)),
        Side::Bottom => ("top", anchor_rect.bottom() + config.distance),
        Side::Left => ("right", viewport.0 - (anchor_rect.x - config.distance)),
        Side::Right => ("left", anchor_rect.right() + config.distance),
    };

    // The cross-axis coordinate comes from the alignment plus skidding. Along a
    // horizontal cross axis both follow the text direction: `start` is the right
    // edge in right-to-left.
    let mut cross = if side.is_vertical() {
        let skidding = if config.rtl { -config.skidding } else { config.skidding };
        let x = match (config.align, config.rtl) {
            (Align::Start, false) | (Align::End, true) => anchor_rect.x,
            (Align::Center, _) => anchor_rect.center_x() - popup_width / 2.0,
            (Align::End, false) | (Align::Start, true) => anchor_rect.right() - popup_width,
        };
        x + skidding
    } else {
        let y = match config.align {
            Align::Start => anchor_rect.y,
            Align::Center => anchor_rect.center_y() - popup_height / 2.0,
            Align::End => anchor_rect.bottom() - popup_height,
        };
        y + config.skidding
    };

    // Shift the popup along the cross axis to keep it in view
    if config.shift {
        let (viewport_size, popup_size) = if side.is_vertical() {
            (viewport.0, popup_width)
        } else {
            (viewport.1, popup_height)
        };
        cross = shift_into_view(cross, popup_size, viewport_size, config.shift_padding);
    }

    // And along the main axis, where the side it is on has no room for it. The
    // main coordinate is the distance of its near edge from the edge of the
    // viewport it is measured from, whichever that is, so the same shift
    // serves all four sides.
    let main = if config.shift_main {
        let (viewport_size, popup_size) = if side.is_vertical() {
            (viewport.1, popup_height)
        } else {
            (viewport.0, popup_width)
        };
        shift_into_view(main, popup_size, viewport_size, config.shift_padding)
    } else {
        main
    };

    let (cross_property, cross_reset) = if side.is_vertical() {
        ("left", "right")
    } else {
        ("top", "bottom")
    };
    let main_reset = match side {
        Side::Top => "top",
        Side::Bottom => "bottom",
        Side::Left => "left",
        Side::Right => "right",
    };

    // A popover is positioned in document coordinates so the browser scrolls it
    // with the page; without popover support the popup stays a `position: fixed`
    // element placed in viewport coordinates.
    let absolute = supports_popover(popup);
    let (scroll_x, scroll_y) = if absolute { scroll_offsets() } else { (0.0, 0.0) };
    // `top` and `left` grow with the scroll offset, `bottom` and `right` shrink:
    // they are measured from the far edges of the initial containing block.
    let to_document = |property: &str| match property {
        "top" => scroll_y,
        "bottom" => -scroll_y,
        "left" => scroll_x,
        _ => -scroll_x,
    };

    let style = popup.style();
    popup.class_list().toggle_with_force(FIXED_STRATEGY, !absolute).ok();
    style
        .set_property(main_property, &format!("{}px", main + to_document(main_property)))
        .ok();
    style.set_property(main_reset, "auto").ok();
    style
        .set_property(cross_property, &format!("{}px", cross + to_document(cross_property)))
        .ok();
    style.set_property(cross_reset, "auto").ok();

    Some((side, config.align))
}

fn position_arrow(config: &PopupConfig, popup: &HtmlElement, anchor_rect: &Rect, side: Side, x: f64, y: f64) {
    let Some(arrow) = popup
        .query_selector(":scope > .arrow")
        .ok()
        .flatten()
        .and_then(|arrow| arrow.maybe_into_html())
    else {
        return;
    };

    let style = arrow.style();
    for property in ["top", "right", "bottom", "left"] {
        style.remove_property(property).ok();
    }

    // The properties to align the arrow along the popup's cross axis
    let (start, end) = if side.is_vertical() {
        ("left", "right")
    } else {
        ("top", "bottom")
    };

    // The `start` and `end` placements follow the text direction on a horizontal cross axis
    let (start_edge, end_edge) = if side.is_vertical() && config.rtl {
        (end, start)
    } else {
        (start, end)
    };

    match config.arrow_placement.as_str() {
        "start" => {
            let value = format!("calc({}px - var(--arrow-padding-offset))", config.arrow_padding);
            style.set_property(start_edge, &value).ok();
        },
        "end" => {
            let value = format!("calc({}px - var(--arrow-padding-offset))", config.arrow_padding);
            style.set_property(end_edge, &value).ok();
        },
        "center" => {
            style.set_property(start, "calc(50% - var(--arrow-size-diagonal))").ok();
        },
        // Anchor (default): align the arrow as close to the center of the
        // anchor as possible, considering available space and arrow padding
        _ => {
            let (anchor_center, popup_start, popup_size, arrow_size) = if side.is_vertical() {
                (
                    anchor_rect.center_x(),
                    x,
                    popup.offset_width() as f64,
                    arrow.offset_width() as f64,
                )
            } else {
                (
                    anchor_rect.center_y(),
                    y,
                    popup.offset_height() as f64,
                    arrow.offset_height() as f64,
                )
            };
            let offset = (anchor_center - popup_start - arrow_size / 2.0)
                .min(popup_size - arrow_size - config.arrow_padding)
                .max(config.arrow_padding);
            style.set_property(start, &format!("{offset}px")).ok();
        },
    }

    // Overlap the arrow with the inside edge of the popup border
    style
        .set_property(
            side.opposite().as_str(),
            "calc(var(--arrow-base-offset) - var(--arrow-size-diagonal))",
        )
        .ok();
}

/// Fills the gap between the anchor and the popup with the hover bridge
/// polygon so the pointer never technically leaves them.
fn update_hover_bridge(host: &Element, anchor_rect: &Rect, popup: &HtmlElement, side: Side) {
    if host
        .query_selector(":scope > .popup-hover-bridge")
        .ok()
        .flatten()
        .is_none()
    {
        return;
    }
    let Some(style) = host_style(host) else {
        return;
    };

    let popup_rect = Rect::from_element(popup);

    let (corners, values): ([&str; 8], [f64; 8]) = if side.is_vertical() {
        if anchor_rect.y < popup_rect.y {
            // Anchor is above
            (
                [
                    "top-left-x",
                    "top-left-y",
                    "top-right-x",
                    "top-right-y",
                    "bottom-left-x",
                    "bottom-left-y",
                    "bottom-right-x",
                    "bottom-right-y",
                ],
                [
                    anchor_rect.x,
                    anchor_rect.bottom(),
                    anchor_rect.right(),
                    anchor_rect.bottom(),
                    popup_rect.x,
                    popup_rect.y,
                    popup_rect.right(),
                    popup_rect.y,
                ],
            )
        } else {
            // Anchor is below
            (
                [
                    "top-left-x",
                    "top-left-y",
                    "top-right-x",
                    "top-right-y",
                    "bottom-left-x",
                    "bottom-left-y",
                    "bottom-right-x",
                    "bottom-right-y",
                ],
                [
                    popup_rect.x,
                    popup_rect.bottom(),
                    popup_rect.right(),
                    popup_rect.bottom(),
                    anchor_rect.x,
                    anchor_rect.y,
                    anchor_rect.right(),
                    anchor_rect.y,
                ],
            )
        }
    } else if anchor_rect.x < popup_rect.x {
        // Anchor is on the left
        (
            [
                "top-left-x",
                "top-left-y",
                "top-right-x",
                "top-right-y",
                "bottom-left-x",
                "bottom-left-y",
                "bottom-right-x",
                "bottom-right-y",
            ],
            [
                anchor_rect.right(),
                anchor_rect.y,
                popup_rect.x,
                popup_rect.y,
                anchor_rect.right(),
                anchor_rect.bottom(),
                popup_rect.x,
                popup_rect.bottom(),
            ],
        )
    } else {
        // Anchor is on the right
        (
            [
                "top-left-x",
                "top-left-y",
                "top-right-x",
                "top-right-y",
                "bottom-left-x",
                "bottom-left-y",
                "bottom-right-x",
                "bottom-right-y",
            ],
            [
                popup_rect.right(),
                popup_rect.y,
                anchor_rect.x,
                anchor_rect.y,
                popup_rect.right(),
                popup_rect.bottom(),
                anchor_rect.x,
                anchor_rect.bottom(),
            ],
        )
    };

    for (corner, value) in corners.iter().zip(values) {
        style
            .set_property(&format!("--hover-bridge-{corner}"), &format!("{value}px"))
            .ok();
    }
}

/// Shows or hides the body as a popover, so it is painted in the top layer.
/// Both calls throw when the body is already in the requested state; the popup
/// state is driven by the `active` class, so that is nothing to act on.
fn set_popover_open(host: &Element, open: bool) {
    let Some(body) = popup_body(host) else {
        return;
    };
    if open {
        body.show_popover().ok();
    } else {
        body.hide_popover().ok();
    }
}

/// Activates or deactivates the positioning logic: `.popup-body` is only
/// displayed while the host has the `active` class.
pub fn set_popup_active(host: &Element, active: bool) {
    host.class_list().toggle_with_force("active", active).ok();
    set_popover_open(host, active);

    if active {
        reposition(host);
    } else {
        host.remove_attribute("data-current-placement").ok();
        if let Some(style) = host_style(host) {
            style.remove_property("--auto-size-available-width").ok();
            style.remove_property("--auto-size-available-height").ok();
        }
    }
}

fn reposition_active_popups() {
    let Ok(popups) = dom::existing::document().query_selector_all(".popup.active") else {
        return;
    };
    for i in 0..popups.length() {
        if let Some(host) = popups.get(i).and_then(|node| node.maybe_into_element()) {
            reposition(&host);
        }
    }
}

/// Positions every active `.popup` on the page, opening the popovers a render
/// has reset. Run it after every render.
pub fn init_popups() {
    for host in dom::existing::select_all_elements(".popup.active") {
        set_popover_open(&host, true);
    }
    reposition_active_popups();
}

/// Installs the window-level listeners that keep active popups anchored while
/// the page scrolls or resizes (the `autoUpdate` part of floating-ui), or the
/// text direction changes.
pub fn listen_popups() {
    observe_direction_changes(reposition_active_popups);

    let window = dom::existing::window();

    // Scroll events don't bubble, but they do capture, so a capturing
    // listener on the window sees scrolling of any nested container too.
    let options = AddEventListenerOptions::new();
    options.set_capture(true);
    options.set_passive(true);
    window.add_steady_event_listener_with_options(
        "scroll",
        |_| {
            reposition_active_popups();
        },
        &options,
    );

    window.add_steady_event_listener("resize", |_| {
        reposition_active_popups();
    });
}

#[cfg(test)]
mod tests {
    use super::shift_into_view;

    #[test]
    fn span_in_view_stays() {
        assert_eq!(shift_into_view(100.0, 200.0, 800.0, 8.0), 100.0);
        assert_eq!(shift_into_view(8.0, 200.0, 800.0, 8.0), 8.0);
        assert_eq!(shift_into_view(592.0, 200.0, 800.0, 8.0), 592.0);
    }

    #[test]
    fn span_beyond_an_edge_is_shifted_back() {
        // Past the far edge: a submenu beside an item at the right of a narrow screen
        assert_eq!(shift_into_view(300.0, 200.0, 360.0, 8.0), 152.0);
        // Before the near edge
        assert_eq!(shift_into_view(-40.0, 200.0, 800.0, 8.0), 8.0);
    }

    #[test]
    fn span_too_long_keeps_its_start_in_view() {
        assert_eq!(shift_into_view(100.0, 400.0, 360.0, 8.0), 8.0);
    }
}
