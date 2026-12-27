use hypertext::prelude::{GlobalAttributes, hypertext_elements};
use hypertext::{RenderableExt, rsx};

use crate::appearance::Appearance::*;
use crate::attributes::CommonAttributeSetters;
use crate::class::LABEL;
use crate::component::input::InputType::*;
use crate::component::input::{Input, TextField};

#[test]
fn default() {
    let input_markup = r#"<div class="input form-control accent"><div class="text-field"><input class="control" type="text"></div></div>"#;

    let input = Input::builder();
    assert_eq!(input.render().as_inner(), input_markup);

    let input = rsx! { <Input /> };
    assert_eq!(input.render().as_inner(), input_markup);
}

#[test]
fn input_type() {
    let input_markup = r#"<div class="input form-control accent"><div class="text-field"><input class="control" type="email"></div></div>"#;

    let input = Input::builder().input_type(Email);
    assert_eq!(input.render().as_inner(), input_markup);

    let input = rsx! { <Input input_type=Email /> };
    assert_eq!(input.render().as_inner(), input_markup);
}

#[test]
fn shorthand_label_and_hint() {
    let input_markup = r#"<div class="input form-control accent"><label class="label">Name</label><div class="text-field"><input class="control" type="text" placeholder="Enter your name"></div><small class="hint">What should we call you?</small></div>"#;

    let input = Input::builder()
        .label("Name")
        .hint("What should we call you?")
        .placeholder("Enter your name");
    assert_eq!(input.render().as_inner(), input_markup);
}

#[test]
fn states() {
    let input_markup = r#"<div class="input form-control required outlined"><div class="text-field"><input class="control" type="text" disabled="true" readonly="true" required="true"></div></div>"#;

    let input = Input::builder()
        .appearance(Outlined)
        .disabled(true)
        .readonly(true)
        .required(true);
    assert_eq!(input.render().as_inner(), input_markup);
}

#[test]
fn additional_attributes() {
    let input_markup = r#"<div id="email" class="input form-control accent test" style="color: red"><div class="text-field"><input class="control" type="email" name="email" value="a@b.c"></div></div>"#;

    let input = Input::builder()
        .input_type(Email)
        .name("email")
        .value("a@b.c")
        .id("email")
        .class("test")
        .style("color: red");
    assert_eq!(input.render().as_inner(), input_markup);
}

#[test]
fn composite_children() {
    let input_markup = r#"<div class="input form-control accent"><label class="label"><div class="custom">Input label</div></label><div class="text-field"><input class="control" type="text" placeholder="Enter your name"></div><small class="hint">Input hint</small></div>"#;

    let input = rsx! {
        <Input hint="Input hint">
            <label class=LABEL><div class="custom">"Input label"</div></label>
            <TextField placeholder="Enter your name" />
        </Input>
    };
    assert_eq!(input.render().as_inner(), input_markup);
}

#[test]
fn double_text_field() {
    let input_markup = r#"<div class="input form-control accent"><div class="text-field"><input class="control" type="text" placeholder="first"></div><div class="text-field"><input class="control" type="text" placeholder="second"></div></div>"#;

    let input = rsx! {
        <Input placeholder="first">
            <TextField placeholder="second" />
        </Input>
    };
    assert_eq!(input.render().as_inner(), input_markup);
}
