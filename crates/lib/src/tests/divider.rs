use hypertext::{RenderableExt, rsx};

use crate::attributes::CommonAttributeSetters;
use crate::layout::divider::DividerLabelPlacement::*;
use crate::layout::divider::{Divider, DividerLabelPlacement};
use crate::orientation::Orientation::*;

#[test]
fn default() {
    let divider_markup = r#"<div class="divider" role="separator" aria-orientation="horizontal"></div>"#;

    let divider = Divider::builder();
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider/> };
    assert_eq!(divider.render().as_inner(), divider_markup);
}

#[test]
fn orientation() {
    let divider_markup = r#"<div class="divider" role="separator" aria-orientation="horizontal"></div>"#;

    let divider = Divider::builder().orientation(Horizontal);
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider orientation=Horizontal/> };
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider_markup = r#"<div class="divider vertical" role="separator" aria-orientation="vertical"></div>"#;

    let divider = Divider::builder().orientation(Vertical);
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider orientation=Vertical/> };
    assert_eq!(divider.render().as_inner(), divider_markup);
}

#[test]
fn additional_attributes() {
    let divider_markup = r#"<div id="the-divider" class="divider test" style="--width: 4px" role="separator" aria-orientation="horizontal"></div>"#;

    let divider = Divider::builder().id("the-divider").class("test").style("--width: 4px");
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider id="the-divider" class="test" style="--width: 4px"/> };
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider_markup = r#"<div class="divider vertical" style="--color: red; --spacing: 2rem" role="separator" aria-orientation="vertical"></div>"#;

    let divider = Divider::builder()
        .orientation(Vertical)
        .style("--color: red")
        .style("--spacing: 2rem");
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider orientation=Vertical style="--color: red" style="--spacing: 2rem"/> };
    assert_eq!(divider.render().as_inner(), divider_markup);
}

#[test]
fn label() {
    let divider_markup = r#"<div class="divider with-label" role="separator" aria-orientation="horizontal"><span class="divider-label">or</span></div>"#;

    let divider = Divider::builder().children(&"or");
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider>"or"</Divider> };
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider_markup = r#"<div class="divider vertical with-label" role="separator" aria-orientation="vertical"><span class="divider-label">vs</span></div>"#;

    let divider = Divider::builder().orientation(Vertical).children(&"vs");
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider orientation=Vertical>"vs"</Divider> };
    assert_eq!(divider.render().as_inner(), divider_markup);
}

#[test]
fn label_placement() {
    let divider_markup = r#"<div class="divider with-label label-start" style="--label-offset: 4rem" role="separator" aria-orientation="horizontal"><span class="divider-label">Start</span></div>"#;

    let divider = Divider::builder()
        .label_placement(Start)
        .style("--label-offset: 4rem")
        .children(&"Start");
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider label_placement=Start style="--label-offset: 4rem">"Start"</Divider> };
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider_markup = r#"<div class="divider with-label label-end" role="separator" aria-orientation="horizontal"><span class="divider-label">End</span></div>"#;

    let divider = rsx! { <Divider label_placement=End>"End"</Divider> };
    assert_eq!(divider.render().as_inner(), divider_markup);

    // The centre is the default, and carries no class of its own
    let divider_markup = r#"<div class="divider with-label" role="separator" aria-orientation="horizontal"><span class="divider-label">Center</span></div>"#;

    let divider = rsx! { <Divider label_placement=(DividerLabelPlacement::Center)>"Center"</Divider> };
    assert_eq!(divider.render().as_inner(), divider_markup);
}

#[test]
fn label_placement_without_label() {
    // Without a label there is nothing to place: the divider stays a plain line
    let divider_markup = r#"<div class="divider" role="separator" aria-orientation="horizontal"></div>"#;

    let divider = rsx! { <Divider label_placement=Start/> };
    assert_eq!(divider.render().as_inner(), divider_markup);
}

#[test]
fn accessible_name() {
    let divider_markup = r#"<div class="divider with-label" role="separator" aria-label="or sign in another way" aria-orientation="horizontal"><span class="divider-label">or</span></div>"#;

    let divider = Divider::builder().aria_label("or sign in another way").children(&"or");
    assert_eq!(divider.render().as_inner(), divider_markup);

    let divider = rsx! { <Divider aria_label="or sign in another way">"or"</Divider> };
    assert_eq!(divider.render().as_inner(), divider_markup);
}
