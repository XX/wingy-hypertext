use std::borrow::Cow;

use derive_more::{AsMut, AsRef};
use hypertext::prelude::{GlobalAttributes, hypertext_elements};
use hypertext::{Buffer, Renderable, rsx};
use iconic::fontawesome;
use wingy_hypertext_macros::{Props, const_str};

use crate::action::ActionSetters;
use crate::appearance::Appearance::Plain;
use crate::attributes::{CommonAttributeSetters, CommonAttrs, NamedAttribute};
use crate::class::{COPY_BUTTON, COPY_BUTTON_COPY, COPY_BUTTON_ERROR, COPY_BUTTON_SUCCESS, ICON};
use crate::component::button::Button;
use crate::text;

#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = COPY_BUTTON)]
#[props(builder)]
pub struct CopyButton<'a> {
    pub disabled: bool,

    #[prop(into)]
    pub from: Option<Cow<'a, str>>,

    /// Announced to assistive devices when the value is copied; "Copied" by default.
    #[prop(into)]
    pub copied_text: Option<Cow<'a, str>>,

    /// Announced when it could not be; "Error" by default.
    #[prop(into)]
    pub error_text: Option<Cow<'a, str>>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for CopyButton<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        rsx! {
            @let classes = {
                let mut classes = self.attributes.classes.clone();
                classes.insert(0, Self::CLASS.into());
                classes
            };
            @let from = format!(r#"{{"from":"{}"}}"#, self.from.as_deref().unwrap_or(""));

            @let attributes = {
                let mut attributes = self.attributes.clone();
                if let Some(copied) = &self.copied_text {
                    attributes.add_attr(NamedAttribute::new(text::COPIED.into(), copied as _));
                }
                if let Some(error) = &self.error_text {
                    attributes.add_attr(NamedAttribute::new(text::ERROR.into(), error as _));
                }
                attributes
            };

            <Button attributes classes appearance=Plain disabled=(self.disabled) action="copy" action_args=from>
                @if let Some(children) = self.children {
                    (children)
                } @else {
                    <span class=(ICON, " ", COPY_BUTTON_COPY)>
                        (fontawesome::regular::Copy)
                    </span>
                    <span class=(ICON, " ", COPY_BUTTON_SUCCESS) hidden>
                        (fontawesome::solid::Check)
                    </span>
                    <span class=(ICON, " ", COPY_BUTTON_ERROR) hidden>
                        (fontawesome::solid::Xmark)
                    </span>
                }
            </Button>
        }
        .render_to(buffer);
    }
}
