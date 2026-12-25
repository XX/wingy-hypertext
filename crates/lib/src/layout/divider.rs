use std::borrow::Cow;

use derive_more::{AsMut, AsRef};
use hypertext::prelude::{AriaAttributes, GlobalAttributes, hypertext_elements};
use hypertext::{Buffer, Renderable, rsx};
use wingy_hypertext_macros::{Props, const_str};

use crate::attributes::{CommonAttributeGetters, CommonAttrs};
use crate::class::{DIVIDER, DIVIDER_LABEL, LABEL_END, LABEL_START, WITH_LABEL};
use crate::orientation::Orientation;

/// Where the label sits along a [`Divider`].
#[derive(Copy, Clone, Debug, Default, PartialEq, Eq)]
pub enum DividerLabelPlacement {
    Start,
    #[default]
    Center,
    End,
}

impl DividerLabelPlacement {
    pub const fn as_class(self) -> &'static str {
        match self {
            Self::Start => LABEL_START,
            Self::Center => "",
            Self::End => LABEL_END,
        }
    }
}

/// A horizontal or vertical separator line that visually separates or groups
/// adjacent elements. The line's look is adjusted with the `--color`, `--width`
/// and `--spacing` custom properties.
///
/// The children are an optional label shown on the line — "or" between two
/// ways to sign in, say — or a decorative icon:
///
/// ```ignore
/// rsx! {
///     <Divider>"or"</Divider>
///     <Divider label_placement=Start style="--label-offset: 4rem">"Section"</Divider>
/// }
/// ```
///
/// The space between the label and the lines is `--label-spacing`, and
/// `--label-offset` is the length of the line between the edge and a label
/// placed at the start or the end.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = DIVIDER)]
#[props(builder)]
pub struct Divider<'a> {
    #[prop(impl_from)]
    pub orientation: Orientation,

    pub label_placement: DividerLabelPlacement,

    /// The accessible name of the divider. The children of a separator are
    /// presentational, so a label is not announced by itself: the client names
    /// the divider by the text of its label, unless the name is given here.
    /// Give it when the page works without the client, or when the label reads
    /// differently from what it shows. A decorative label needs no name.
    #[prop(into)]
    pub aria_label: Option<Cow<'a, str>>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl Renderable for Divider<'_> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let (with_label, placement) = if self.children.is_some() {
            (WITH_LABEL, self.label_placement.as_class())
        } else {
            ("", "")
        };
        let class_line =
            self.class_line_with(&[Self::CLASS, self.orientation.as_vertical_class(), with_label, placement]);
        let style_line = self.style_line_with(&[]);

        rsx! {
            <div
                id=[id]
                class=[&class_line]
                style=[&style_line]
                role="separator"
                aria-label=[&self.aria_label]
                aria-orientation=(self.orientation.into_str())
                (self.get_attrs())
            >
                @if let Some(label) = self.children {
                    <span class=DIVIDER_LABEL>(label)</span>
                }
            </div>
        }
        .render_to(buffer);
    }
}
