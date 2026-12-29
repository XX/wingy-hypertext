use std::borrow::Cow;

use derive_more::{AsMut, AsRef};
use hypertext::prelude::{AriaAttributes, GlobalAttributes, hypertext_elements};
use hypertext::{Buffer, Renderable, rsx};
use iconic::fontawesome_ext;
use wingy_hypertext_macros::{Props, const_str};

use crate::attributes::{CommonAttributeGetters, CommonAttributeSetters, CommonAttrs};
use crate::class::{
    CODE_EXAMPLE, CODE_EXAMPLE_BUTTONS, CODE_EXAMPLE_CONTENT, CODE_EXAMPLE_DIR, CODE_EXAMPLE_DIR_LTR,
    CODE_EXAMPLE_DIR_RTL, CODE_EXAMPLE_PREVIEW, CODE_EXAMPLE_RESIZER, CODE_EXAMPLE_SOURCE, CODE_EXAMPLE_THEME,
    CODE_EXAMPLE_THEME_DARK, CODE_EXAMPLE_THEME_LIGHT, CODE_EXAMPLE_TOGGLE, DARK, ICON, NO_ANIMATION, OPEN,
    UNSTYLED_BUTTON,
};
use crate::component::copy_button::CopyButton;
use crate::text;

#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = CODE_EXAMPLE)]
#[props(builder)]
pub struct CodeExample<'a> {
    pub open: bool,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for CodeExample<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let classes = [Self::CLASS, if self.open { OPEN } else { "" }];
        let class_line = self.class_line_with(&classes);
        let style_line = self.style_line_with(&[]);

        rsx! {
            <div id=[id] class=[&class_line] style=[&style_line] (self.get_attrs())>
                (self.children)
            </div>
        }
        .render_to(buffer);
    }
}

/// The live preview of a [`CodeExample`]. The children are wrapped into a
/// `code-example-content` element, the one the text direction switched by
/// [`CodeExampleButton`] applies to, so the resizer stays in place.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = CODE_EXAMPLE_PREVIEW)]
#[props(builder)]
pub struct CodeExamplePreview<'a> {
    pub resize: bool,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for CodeExamplePreview<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let class_line = self.class_line_with(&[Self::CLASS]);
        let style_line = self.style_line_with(&[]);

        rsx! {
            <div id=[id] class=[&class_line] style=[&style_line] (self.get_attrs())>
                <div class=CODE_EXAMPLE_CONTENT>
                    (self.children)
                </div>
                @if self.resize {
                    <div class=CODE_EXAMPLE_RESIZER>
                        <span class=ICON>
                            (fontawesome_ext::regular::GripLinesVertical)
                        </span>
                    </div>
                }
            </div>
        }
        .render_to(buffer);
    }
}

#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = CODE_EXAMPLE_SOURCE)]
#[props(builder)]
pub struct CodeExampleSource<'a> {
    #[prop(into)]
    pub code_block_id: Option<Cow<'a, str>>,

    pub copy_button: bool,

    pub is_not_animated: bool,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for CodeExampleSource<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let class_line = self.class_line_with(&[Self::CLASS, if self.is_not_animated { NO_ANIMATION } else { "" }]);
        let style_line = self.style_line_with(&[]);

        rsx! {
            @let code_block_id = self
                .code_block_id
                .clone()
                .or_else(|| id.map(|id| Cow::Owned(format!("{id}-code-block"))));

            <div id=[id] class=[&class_line] style=[&style_line] (self.get_attrs())>
                <pre id=[code_block_id.as_ref()]>
                    (self.children)
                    @if self.copy_button {
                        <CopyButton class=DARK from=(code_block_id.unwrap_or_default()) />
                    }
                </pre>
            </div>
        }
        .render_to(buffer);
    }
}

/// The button bar of a [`CodeExample`]: the toggle showing and hiding the
/// source, with the children as its label, and optional extra buttons.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = CODE_EXAMPLE_BUTTONS)]
#[props(builder)]
pub struct CodeExampleButton<'a> {
    /// Renders a button switching the color scheme of the preview between light
    /// and dark, independently of the page. Its icon shows the scheme the
    /// preview is currently displayed in. The behavior is implemented in
    /// `wingy-hypertext-web` (`layout::code_example`).
    pub color_scheme: bool,

    /// Renders a button switching the text direction of the preview content
    /// between left-to-right and right-to-left, by setting the `dir` attribute
    /// on it. Its icon shows the current direction. The behavior is implemented
    /// in `wingy-hypertext-web` (`layout::code_example`).
    pub direction: bool,

    /// The name of the color scheme button; "Toggle color scheme" by default.
    #[prop(into)]
    pub color_scheme_label: Option<Cow<'a, str>>,

    /// The name of the direction button; "Toggle text direction" by default.
    #[prop(into)]
    pub direction_label: Option<Cow<'a, str>>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for CodeExampleButton<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let class_line = self.class_line_with(&[Self::CLASS]);
        let style_line = self.style_line_with(&[]);

        let color_scheme_label = self
            .color_scheme_label
            .as_deref()
            .unwrap_or(text::default::TOGGLE_COLOR_SCHEME);
        let direction_label = self
            .direction_label
            .as_deref()
            .unwrap_or(text::default::TOGGLE_DIRECTION);

        rsx! {
            <div id=[id] class=[&class_line] style=[&style_line] (self.get_attrs())>
                <button class=(CODE_EXAMPLE_TOGGLE, " ", UNSTYLED_BUTTON) type="button">
                    (self.children)
                    " "
                    <span class=ICON>
                        (fontawesome_ext::regular::ChevronDown)
                    </span>
                </button>
                @if self.color_scheme {
                    <button
                        class=(CODE_EXAMPLE_THEME, " ", UNSTYLED_BUTTON)
                        type="button"
                        title=(color_scheme_label)
                        aria-label=(color_scheme_label)
                    >
                        <span class=(ICON, " ", CODE_EXAMPLE_THEME_LIGHT)>
                            (fontawesome_ext::regular::SunBright)
                        </span>
                        <span class=(ICON, " ", CODE_EXAMPLE_THEME_DARK)>
                            (fontawesome_ext::regular::MoonStars)
                        </span>
                    </button>
                }
                @if self.direction {
                    <button
                        class=(CODE_EXAMPLE_DIR, " ", UNSTYLED_BUTTON)
                        type="button"
                        title=(direction_label)
                        aria-label=(direction_label)
                    >
                        <span class=(ICON, " ", CODE_EXAMPLE_DIR_LTR)>
                            (fontawesome_ext::regular::AlignLeft)
                        </span>
                        <span class=(ICON, " ", CODE_EXAMPLE_DIR_RTL)>
                            (fontawesome_ext::regular::AlignRight)
                        </span>
                    </button>
                }
            </div>
        }
        .render_to(buffer);
    }
}
