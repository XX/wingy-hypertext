use hypertext::prelude::{GlobalAttributes, hypertext_elements};
use hypertext::{RenderableExt, rsx};
use iconic::fontawesome;

use crate::attributes::CommonAttributeSetters;
use crate::class::{BOTTOM, START, TOP};
use crate::layout::INVISIBLE;
use crate::layout::drawer::DrawerPlacement::*;
use crate::layout::drawer::{Drawer, DrawerBody, DrawerFooter, DrawerHeader, DrawerHeaderActions, DrawerTitle};

/// The close button icon is rendered from the `iconic` crate; build the
/// expected header markup dynamically so the tests don't hardcode the SVG.
fn header(title: &str) -> String {
    let icon = rsx! { (fontawesome::solid::Xmark) }.render().into_inner();
    format!(
        concat!(
            r#"<div class="drawer-header"><h2 class="drawer-title">{title}</h2>"#,
            r#"<div class="drawer-header-actions">"#,
            r#"<button class="button neutral plain drawer-close" data-drawer="close" aria-label="Close">"#,
            r#"<span class="icon">{icon}</span></button></div></div>"#,
        ),
        title = title,
        icon = icon,
    )
}

#[test]
fn default() {
    let expected = r#"<dialog class="drawer start"></dialog>"#;

    let drawer = Drawer::builder();
    assert_eq!(drawer.render().as_inner(), &expected);

    let drawer = rsx! { <Drawer/> };
    assert_eq!(drawer.render().as_inner(), &expected);

    let drawer = rsx! { <Drawer></Drawer> };
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn title() {
    let expected = format!(r#"<dialog class="drawer start">{}</dialog>"#, header("Drawer"));

    let drawer_header = DrawerHeader::builder().children(&"Drawer");
    let drawer = Drawer::builder().children(&drawer_header);
    assert_eq!(drawer.render().as_inner(), &expected);

    let drawer = rsx! { <Drawer><DrawerHeader>"Drawer"</DrawerHeader></Drawer> };
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn placement() {
    for placement_class in [START, BOTTOM, TOP] {
        let expected = format!(r#"<dialog class="drawer {placement_class}"></dialog>"#);
        let actual = match placement_class {
            START => rsx! { <Drawer placement=Start/> }.render().into_inner(),
            BOTTOM => rsx! { <Drawer placement=Bottom/> }.render().into_inner(),
            TOP => rsx! { <Drawer placement=Top/> }.render().into_inner(),
            _ => unreachable!(),
        };
        assert_eq!(actual, expected);
    }

    let expected = r#"<dialog class="drawer start"></dialog>"#;
    let drawer = Drawer::builder().placement(Start);
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn with_empty_body() {
    let expected = r#"<dialog class="drawer start"><div class="drawer-body"></div></dialog>"#;

    let drawer_body = DrawerBody::builder();
    let drawer = Drawer::builder().children(&drawer_body);
    assert_eq!(drawer.render().as_inner(), &expected);

    let drawer = rsx! { <Drawer><DrawerBody/></Drawer> };
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn flags() {
    let expected = r#"<dialog class="drawer start" data-open="" data-light-dismiss=""></dialog>"#;

    let drawer = Drawer::builder().open(true).light_dismiss(true);
    assert_eq!(drawer.render().as_inner(), &expected);

    let drawer = rsx! { <Drawer open=true light_dismiss=true/> };
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn header_and_body() {
    let expected = format!(
        r#"<dialog class="drawer start">{}<div class="drawer-body">Hello, world!</div></dialog>"#,
        header(INVISIBLE)
    );

    let drawer = rsx! { <Drawer><DrawerHeader/><DrawerBody>"Hello, world!"</DrawerBody></Drawer> };
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn footer_and_header_actions() {
    let drawer = rsx! {
        <Drawer>
            <DrawerHeader bare=true>
                <DrawerTitle>"Drawer"</DrawerTitle>
                <DrawerHeaderActions>
                    <span class="new-window"></span>
                </DrawerHeaderActions>
            </DrawerHeader>
            <DrawerBody>"Body"</DrawerBody>
            <DrawerFooter>
                <button>"Close"</button>
            </DrawerFooter>
        </Drawer>
    };

    let icon = fontawesome::solid::Xmark.render().into_inner();
    let expected = format!(
        concat!(
            r#"<dialog class="drawer start"><div class="drawer-header">"#,
            r#"<h2 class="drawer-title">Drawer</h2><div class="drawer-header-actions">"#,
            r#"<span class="new-window"></span>"#,
            r#"<button class="button neutral plain drawer-close" data-drawer="close" aria-label="Close">"#,
            r#"<span class="icon">{icon}</span></button></div></div>"#,
            r#"<div class="drawer-body">Body</div>"#,
            r#"<div class="drawer-footer"><button>Close</button></div></dialog>"#,
        ),
        icon = icon,
    );
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn additional_attributes() {
    let expected = r#"<dialog id="the-drawer" class="drawer start test" style="--size: 50vw"></dialog>"#;

    let drawer = Drawer::builder().id("the-drawer").class("test").style("--size: 50vw");
    assert_eq!(drawer.render().as_inner(), &expected);

    let drawer = rsx! { <Drawer id="the-drawer" class="test" style="--size: 50vw"/> };
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn named_by_title() {
    let expected = format!(
        r#"<dialog id="menu" class="drawer start" aria-labelledby="menu-title">{}</dialog>"#,
        header("Menu").replace(
            r#"<h2 class="drawer-title">"#,
            r#"<h2 id="menu-title" class="drawer-title">"#
        ),
    );

    let drawer_header = DrawerHeader::builder().title_id("menu-title").children(&"Menu");
    let drawer = Drawer::builder()
        .id("menu")
        .aria_labelledby("menu-title")
        .children(&drawer_header);
    assert_eq!(drawer.render().as_inner(), &expected);

    let drawer = rsx! {
        <Drawer id="menu" aria_labelledby="menu-title">
            <DrawerHeader title_id="menu-title">"Menu"</DrawerHeader>
        </Drawer>
    };
    assert_eq!(drawer.render().as_inner(), &expected);

    // A bare header renders no title of its own: the id goes to the title itself
    let drawer = rsx! {
        <Drawer id="menu" aria_labelledby="menu-title">
            <DrawerHeader bare=true title_id="ignored">
                <DrawerTitle id="menu-title">"Menu"</DrawerTitle>
                <DrawerHeaderActions/>
            </DrawerHeader>
        </Drawer>
    };
    assert_eq!(drawer.render().as_inner(), &expected);
}

#[test]
fn named_without_header() {
    let expected = r#"<dialog class="drawer start" aria-label="Menu"><div class="drawer-body">Body</div></dialog>"#;

    let drawer_body = DrawerBody::builder().children(&"Body");
    let drawer = Drawer::builder().aria_label("Menu").children(&drawer_body);
    assert_eq!(drawer.render().as_inner(), &expected);

    let drawer = rsx! { <Drawer aria_label="Menu"><DrawerBody>"Body"</DrawerBody></Drawer> };
    assert_eq!(drawer.render().as_inner(), &expected);
}
