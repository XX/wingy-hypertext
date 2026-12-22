use std::borrow::Cow;

use derive_more::{AsMut, AsRef};
use hypertext::prelude::{GlobalAttributes, hypertext_elements};
use hypertext::{Buffer, Renderable, rsx};
use iconic::fontawesome_ext;
use iconic::icon::Icon;
use strum::{AsRefStr, IntoStaticStr};
use wingy_hypertext_macros::{Props, const_str};

use crate::appearance::Appearance::Plain;
use crate::attributes::{CommonAttributeSetters, CommonAttrs, NamedAttribute};
use crate::attrs;
use crate::class::{CLUSTER, COLOR_SCHEME_RADIO_GROUP, COLOR_SCHEME_SELECTOR, GAP_XS, ICON, SIZE_SMALL};
use crate::component::button::Button;
use crate::component::dropdown::{Dropdown, DropdownItem, DropdownItemIcon, DropdownItemLabel, DropdownMenu};
use crate::component::radio::{Radio, RadioAppearance};
use crate::component::radio_group::RadioGroup;
use crate::helper::popup::PopupPlacement::BottomEnd;
use crate::layout::divider::Divider;
use crate::orientation::Orientation;

#[derive(Copy, Clone, Debug, Default, IntoStaticStr, AsRefStr, PartialEq, Eq)]
#[strum(const_into_str, serialize_all = "kebab-case")]
pub enum ColorScheme {
    Light,
    Dark,
    /// Follows the system preference.
    #[default]
    Auto,
}

impl ColorScheme {
    pub fn parse(value: &str) -> Option<Self> {
        match value {
            value if value == ColorScheme::Light.as_ref() => Some(Self::Light),
            value if value == ColorScheme::Dark.as_ref() => Some(Self::Dark),
            value if value == ColorScheme::Auto.as_ref() => Some(Self::Auto),
            _ => None,
        }
    }
}

/// The texts shared by the color scheme selectors; the ones left unset fall back
/// to English. Set them with [`ColorSchemeLabelSetters`].
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ColorSchemeLabels<'a> {
    /// The accessible name of the selector.
    pub title: Option<Cow<'a, str>>,
    pub light: Option<Cow<'a, str>>,
    pub dark: Option<Cow<'a, str>>,
    pub auto: Option<Cow<'a, str>>,
}

impl<'a> ColorSchemeLabels<'a> {
    pub fn new() -> Self {
        Self::default()
    }

    /// The label of the `scheme` option.
    pub fn of(&self, scheme: ColorScheme) -> &str {
        let (label, default) = match scheme {
            ColorScheme::Light => (&self.light, "Light"),
            ColorScheme::Dark => (&self.dark, "Dark"),
            ColorScheme::Auto => (&self.auto, "System"),
        };
        label.as_deref().unwrap_or(default)
    }
}

pub trait ColorSchemeLabelSetters<'a> {
    fn title(mut self, title: impl Into<Cow<'a, str>>) -> Self
    where
        Self: Sized,
    {
        self.set_title(title);
        self
    }

    fn label_light(mut self, label_light: impl Into<Cow<'a, str>>) -> Self
    where
        Self: Sized,
    {
        self.set_label_light(label_light);
        self
    }

    fn label_dark(mut self, label_dark: impl Into<Cow<'a, str>>) -> Self
    where
        Self: Sized,
    {
        self.set_label_dark(label_dark);
        self
    }

    fn label_auto(mut self, label_auto: impl Into<Cow<'a, str>>) -> Self
    where
        Self: Sized,
    {
        self.set_label_auto(label_auto);
        self
    }

    fn color_scheme_labels_mut(&mut self) -> &mut ColorSchemeLabels<'a>;

    fn set_title(&mut self, title: impl Into<Cow<'a, str>>) {
        self.color_scheme_labels_mut().title = Some(title.into());
    }

    fn set_label_light(&mut self, label_light: impl Into<Cow<'a, str>>) {
        self.color_scheme_labels_mut().light = Some(label_light.into());
    }

    fn set_label_dark(&mut self, label_dark: impl Into<Cow<'a, str>>) {
        self.color_scheme_labels_mut().dark = Some(label_dark.into());
    }

    fn set_label_auto(&mut self, label_auto: impl Into<Cow<'a, str>>) {
        self.color_scheme_labels_mut().auto = Some(label_auto.into());
    }
}

impl<'a> ColorSchemeLabelSetters<'a> for ColorSchemeLabels<'a> {
    fn color_scheme_labels_mut(&mut self) -> &mut ColorSchemeLabels<'a> {
        self
    }
}

impl<'a, T: AsMut<ColorSchemeLabels<'a>>> ColorSchemeLabelSetters<'a> for T {
    fn color_scheme_labels_mut(&mut self) -> &mut ColorSchemeLabels<'a> {
        self.as_mut()
    }
}

/// A compact color scheme selector: an icon button opening a menu with the
/// schemes. [`ColorSchemeRadioGroup`] shows all of them at once instead.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = COLOR_SCHEME_SELECTOR)]
#[props(builder)]
pub struct ColorSchemeSelector<'a> {
    #[as_ref]
    #[as_mut]
    pub labels: ColorSchemeLabels<'a>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,
}

impl<'a> Renderable for ColorSchemeSelector<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let title = self.labels.title.as_deref().unwrap_or("Toggle color scheme");

        rsx! {
            <Dropdown attributes=(self.attributes.clone()) class=(Self::CLASS) placement=BottomEnd>
                <Button
                    class=SIZE_SMALL
                    appearance=Plain
                    pill=true
                    attrs=(attrs!["title" = &title, "aria-label" = &title])
                >
                    <span class=(ICON, " ", "only-light")>
                        (fontawesome_ext::regular::SunBright)
                    </span>
                    <span class=(ICON, " ", "only-dark")>
                        (fontawesome_ext::regular::MoonStars)
                    </span>
                </Button>
                <DropdownMenu>
                    <DropdownItem checkbox=true value=(ColorScheme::Light.as_ref())>
                        <DropdownItemIcon>(fontawesome_ext::regular::SunBright)</DropdownItemIcon>
                        <DropdownItemLabel>(self.labels.of(ColorScheme::Light))</DropdownItemLabel>
                    </DropdownItem>
                    <DropdownItem checkbox=true value=(ColorScheme::Dark.as_ref())>
                        <DropdownItemIcon>(fontawesome_ext::regular::MoonStars)</DropdownItemIcon>
                        <DropdownItemLabel>(self.labels.of(ColorScheme::Dark))</DropdownItemLabel>
                    </DropdownItem>
                    <Divider/>
                    <DropdownItem checkbox=true value=(ColorScheme::Auto.as_ref())>
                        <DropdownItemLabel>(self.labels.of(ColorScheme::Auto))</DropdownItemLabel>
                    </DropdownItem>
                </DropdownMenu>
            </Dropdown>
        }
        .render_to(buffer);
    }
}

/// A color scheme selector showing all the schemes at once: a [`RadioGroup`] of
/// button radios, horizontal by default. [`ColorSchemeSelector`] is the compact
/// alternative.
///
/// ```ignore
/// rsx! {
///     <ColorSchemeRadioGroup label="Color scheme" hint="Choose how the interface should appear." />
///     <ColorSchemeRadioGroup orientation=Vertical label_auto="Auto" />
/// }
/// ```
///
/// The chosen scheme is only known on the client, so no radio is rendered
/// checked: `init_color_scheme_selectors` of `wingy-hypertext-web` checks it.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = COLOR_SCHEME_RADIO_GROUP)]
#[props(builder)]
pub struct ColorSchemeRadioGroup<'a> {
    #[prop(impl_from)]
    pub orientation: Orientation,

    /// The visible label of the group. Without it, the `title` names the group
    /// for assistive technologies.
    #[prop(into)]
    pub label: Option<Cow<'a, str>>,

    #[prop(into)]
    pub hint: Option<Cow<'a, str>>,

    pub use_icons: bool,

    /// The name of the radios, which must differ between the groups of a page:
    /// radios sharing a name are mutually exclusive. When unset, a unique one
    /// is assigned on the client.
    #[prop(into)]
    pub name: Option<Cow<'a, str>>,

    #[as_ref]
    #[as_mut]
    pub labels: ColorSchemeLabels<'a>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,
}

impl<'a> Renderable for ColorSchemeRadioGroup<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let title = self.labels.title.as_deref().unwrap_or("Color scheme");
        let aria_label = self
            .label
            .is_none()
            .then(|| NamedAttribute::new("aria-label".into(), &title as _));

        rsx! {
            <RadioGroup
                class=(Self::CLASS)
                maybe_attr=(aria_label.clone())
                orientation=(self.orientation)
                self_label=(self.label.clone())
                self_hint=(self.hint.clone())
                attributes=(self.attributes.clone())
            >
                @for (scheme, mybe_icon) in [
                    (ColorScheme::Light, self.use_icons.then_some(Icon::from(fontawesome_ext::regular::SunBright))),
                    (ColorScheme::Dark, self.use_icons.then_some(Icon::from(fontawesome_ext::regular::MoonStars))),
                    (ColorScheme::Auto, None),
                ] {
                    <Radio appearance=(RadioAppearance::Button) self_name=(self.name.clone()) value=(scheme.as_ref())>
                        @if let Some(icon) = mybe_icon {
                            <div class=(CLUSTER, " ", GAP_XS)>
                                <span class=ICON>(icon)</span>
                                <span>(self.labels.of(scheme))</span>
                            </div>
                        }
                        @else {
                            <span>(self.labels.of(scheme))</span>
                        }
                    </Radio>
                }
            </RadioGroup>
        }
        .render_to(buffer);
    }
}
