use hypertext::{RenderableExt, rsx};

use crate::attributes::CommonAttributeSetters;
use crate::class::SIZE_SMALL;
use crate::component::color_scheme_selector::{ColorSchemeLabelSetters, ColorSchemeRadioGroup, ColorSchemeSelector};
use crate::orientation::Orientation::*;

#[test]
fn default_radio_group() {
    let markup = r#"<fieldset class="radio-group form-control horizontal color-scheme-radio-group" role="radiogroup" aria-orientation="horizontal" aria-label="Color scheme"><div class="radio-group-items"><label class="radio radio-button"><input class="control" type="radio" value="light"><span class="radio-indicator"></span><span class="label">Light</span></label><label class="radio radio-button"><input class="control" type="radio" value="dark"><span class="radio-indicator"></span><span class="label">Dark</span></label><label class="radio radio-button"><input class="control" type="radio" value="auto"><span class="radio-indicator"></span><span class="label">System</span></label></div></fieldset>"#;

    assert_eq!(ColorSchemeRadioGroup::builder().render().as_inner(), markup);
    assert_eq!(rsx! { <ColorSchemeRadioGroup/> }.render().as_inner(), markup);
}

#[test]
fn radio_group_props() {
    let markup = r#"<fieldset id="scheme" class="radio-group form-control vertical size-small color-scheme-radio-group" role="radiogroup" aria-orientation="vertical"><legend class="label">Тема</legend><div class="radio-group-items"><label class="radio radio-button"><input class="control" type="radio" name="theme" value="light"><span class="radio-indicator"></span><span class="label">Светлая</span></label><label class="radio radio-button"><input class="control" type="radio" name="theme" value="dark"><span class="radio-indicator"></span><span class="label">Тёмная</span></label><label class="radio radio-button"><input class="control" type="radio" name="theme" value="auto"><span class="radio-indicator"></span><span class="label">Системная</span></label></div><small class="hint">Вид интерфейса</small></fieldset>"#;

    let group = rsx! {
        <ColorSchemeRadioGroup
            id="scheme"
            class=SIZE_SMALL
            orientation=Vertical
            label="Тема"
            hint="Вид интерфейса"
            name="theme"
            label_light="Светлая"
            label_dark="Тёмная"
            label_auto="Системная"
        />
    };
    assert_eq!(group.render().as_inner(), markup);
}

#[test]
fn radio_group_icons() {
    let group = ColorSchemeRadioGroup::builder().use_icons(true).render();
    let html = group.as_inner();

    for label in ["Light", "Dark"] {
        assert!(
            html.contains(&format!("</svg></span><span>{label}</span></span>")),
            "{label}"
        );
    }
    assert_eq!(
        html.matches(r#"<span class="wa-cluster wa-gap-xs"><span class="icon"><svg"#)
            .count(),
        2
    );
    assert!(html.contains(r#"<span class="label">System</span>"#));
}

#[test]
fn radio_group_title() {
    let group = ColorSchemeRadioGroup::builder().title("Тема").render();
    assert!(group.as_inner().contains(r#"aria-label="Тема""#));
}

#[test]
fn selector_labels() {
    let selector = ColorSchemeSelector::builder().render();
    for text in [
        r#"title="Toggle color scheme" aria-label="Toggle color scheme""#,
        ">Light<",
        ">Dark<",
        ">System<",
    ] {
        assert!(selector.as_inner().contains(text), "{text}");
    }

    let selector = ColorSchemeSelector::builder()
        .title("Тема")
        .label_light("Светлая")
        .label_dark("Тёмная")
        .label_auto("Системная")
        .render();
    for text in [
        r#"title="Тема" aria-label="Тема""#,
        ">Светлая<",
        ">Тёмная<",
        ">Системная<",
    ] {
        assert!(selector.as_inner().contains(text), "{text}");
    }
}
