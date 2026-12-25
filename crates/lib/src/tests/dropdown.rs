use hypertext::prelude::hypertext_elements;
use hypertext::{RenderableExt, rsx};
use iconic::{fontawesome, fontawesome_ext};

use crate::attributes::CommonAttributeSetters;
use crate::attrs;
use crate::component::button::Button;
use crate::component::dropdown::DropdownSize::Small;
use crate::component::dropdown::{
    CONTEXT_MENU_ATTR, Dropdown, DropdownItem, DropdownItemDetails, DropdownItemIcon, DropdownItemLabel, DropdownMenu,
    DropdownSubmenu,
};
use crate::helper::popup::PopupPlacement::TopEnd;
use crate::link::LinkSetters;
use crate::link::Target::Blank;
use crate::variant::Variant::Danger;

// The positioning options every dropdown menu is rendered with, after the
// placement and the optional distance and skidding.
const POPUP_OPTIONS: &str =
    r#"data-flip="" data-shift="" data-shift-padding="10" data-auto-size="both" data-auto-size-padding="10""#;

// The dropdown host (`host_attrs`) wrapping the popup that carries the trigger
// and the menu, both of which are composed in as children.
fn dropdown(host_attrs: &str, popup_attrs: &str, content: &str) -> String {
    format!(r#"<div {host_attrs}><div class="popup" {popup_attrs} {POPUP_OPTIONS}>{content}</div></div>"#)
}

fn menu(items: &str) -> String {
    format!(
        r#"<div class="popup-body" popover="manual"><div class="dropdown-menu" role="menu" tabindex="-1" aria-orientation="vertical" hidden>{items}</div></div>"#,
    )
}

#[test]
fn default() {
    let expected = dropdown(r#"class="dropdown""#, r#"data-placement="bottom-start""#, "");

    let dropdown = Dropdown::builder();
    assert_eq!(dropdown.render().as_inner(), &expected);

    let dropdown = rsx! { <Dropdown/> };
    assert_eq!(dropdown.render().as_inner(), &expected);

    let dropdown = rsx! { <Dropdown></Dropdown> };
    assert_eq!(dropdown.render().as_inner(), &expected);
}

#[test]
fn trigger_and_items() {
    let items = concat!(
        r#"<div class="dropdown-item neutral" role="menuitem" tabindex="-1" data-value="edit">"#,
        r#"<span class="dropdown-item-label">Edit</span></div>"#,
        r#"<div class="dropdown-item neutral" role="menuitem" tabindex="-1" data-value="delete">"#,
        r#"<span class="dropdown-item-label">Delete</span></div>"#,
    );
    let expected = dropdown(
        r#"class="dropdown""#,
        r#"data-placement="bottom-start""#,
        &format!(r#"<button>Options</button>{}"#, menu(items)),
    );

    let dropdown = rsx! {
        <Dropdown>
            <button>"Options"</button>
            <DropdownMenu>
                <DropdownItem value="edit">
                    <DropdownItemLabel>"Edit"</DropdownItemLabel>
                </DropdownItem>
                <DropdownItem value="delete">
                    <DropdownItemLabel>"Delete"</DropdownItemLabel>
                </DropdownItem>
            </DropdownMenu>
        </Dropdown>
    };
    assert_eq!(dropdown.render().as_inner(), &expected);
}

#[test]
fn positioning() {
    let expected = dropdown(
        r#"class="dropdown""#,
        r#"data-placement="top-end" data-distance="30" data-skidding="-10""#,
        "",
    );

    let dropdown = Dropdown::builder().placement(TopEnd).distance(30).skidding(-10);
    assert_eq!(dropdown.render().as_inner(), &expected);

    let dropdown = rsx! { <Dropdown placement=TopEnd distance=30 skidding=-10/> };
    assert_eq!(dropdown.render().as_inner(), &expected);
}

#[test]
fn size_and_open() {
    let expected = dropdown(
        r#"class="dropdown size-small" data-open="""#,
        r#"data-placement="bottom-start""#,
        "",
    );

    let dropdown = Dropdown::builder().size(Small).open(true);
    assert_eq!(dropdown.render().as_inner(), &expected);

    let dropdown = rsx! { <Dropdown size=Small open=true/> };
    assert_eq!(dropdown.render().as_inner(), &expected);
}

#[test]
fn empty_menu() {
    let expected = dropdown(r#"class="dropdown""#, r#"data-placement="bottom-start""#, &menu(""));

    let dropdown = rsx! {
        <Dropdown>
            <DropdownMenu/>
        </Dropdown>
    };
    assert_eq!(dropdown.render().as_inner(), &expected);
}

#[test]
fn item_states() {
    let check = fontawesome::solid::Check.render().into_inner();
    let expected = format!(
        concat!(
            r#"<div class="dropdown-item checked neutral" role="menuitemcheckbox" tabindex="-1""#,
            r#" aria-checked="true" data-value="grid" data-label="Show grid">"#,
            r#"<span class="check" aria-hidden="true">{check}</span>"#,
            r#"<span class="dropdown-item-label">Show grid</span></div>"#,
        ),
        check = check,
    );

    let label = rsx! { <DropdownItemLabel>"Show grid"</DropdownItemLabel> };
    let item = DropdownItem::builder()
        .checkbox(true)
        .checked(true)
        .value("grid")
        .label("Show grid")
        .children(&label);
    assert_eq!(item.render().as_inner(), &expected);

    let item = rsx! {
        <DropdownItem checkbox=true checked=true value="grid" label="Show grid">
            <DropdownItemLabel>"Show grid"</DropdownItemLabel>
        </DropdownItem>
    };
    assert_eq!(item.render().as_inner(), &expected);
}

#[test]
fn item_disabled_and_danger() {
    let expected = concat!(
        r#"<div class="dropdown-item disabled danger" role="menuitem" tabindex="-1" aria-disabled="true""#,
        r#" data-value="delete"><span class="dropdown-item-label">Delete</span></div>"#,
    );

    let item = rsx! {
        <DropdownItem variant=Danger disabled=true value="delete">
            <DropdownItemLabel>"Delete"</DropdownItemLabel>
        </DropdownItem>
    };
    assert_eq!(item.render().as_inner(), &expected);
}

#[test]
fn item_icon_and_details() {
    let house = fontawesome::solid::House.render().into_inner();
    let expected = format!(
        concat!(
            r#"<div class="dropdown-item neutral" role="menuitem" tabindex="-1" data-value="home">"#,
            r#"<span class="dropdown-item-icon">{house}</span>"#,
            r#"<span class="dropdown-item-label">Home</span>"#,
            r#"<span class="dropdown-item-details">⌘H</span></div>"#,
        ),
        house = house,
    );

    let item = rsx! {
        <DropdownItem value="home">
            <DropdownItemIcon>(fontawesome::solid::House)</DropdownItemIcon>
            <DropdownItemLabel>"Home"</DropdownItemLabel>
            <DropdownItemDetails>"⌘H"</DropdownItemDetails>
        </DropdownItem>
    };
    assert_eq!(item.render().as_inner(), &expected);
}

#[test]
fn item_submenu() {
    let chevron = fontawesome_ext::regular::ChevronRight.render().into_inner();
    let expected = format!(
        concat!(
            r#"<div class="dropdown-item neutral" role="menuitem" tabindex="-1""#,
            r#" aria-haspopup="menu" aria-expanded="false">"#,
            r#"<span class="dropdown-item-label">Export</span>"#,
            r#"<span class="submenu-icon" aria-hidden="true">{chevron}</span>"#,
            r#"<div class="dropdown-submenu" role="menu" tabindex="-1" aria-orientation="vertical" popover="manual" hidden>"#,
            r#"<div class="dropdown-item neutral" role="menuitem" tabindex="-1" data-value="pdf">"#,
            r#"<span class="dropdown-item-label">PDF</span></div></div></div>"#,
        ),
        chevron = chevron,
    );

    let item = rsx! {
        <DropdownItem submenu=true>
            <DropdownItemLabel>"Export"</DropdownItemLabel>
            <DropdownSubmenu>
                <DropdownItem value="pdf">
                    <DropdownItemLabel>"PDF"</DropdownItemLabel>
                </DropdownItem>
            </DropdownSubmenu>
        </DropdownItem>
    };
    assert_eq!(item.render().as_inner(), &expected);
}

#[test]
fn item_adjacent_alignment() {
    let expected = concat!(
        r#"<div class="dropdown-item checkbox-adjacent submenu-adjacent neutral" role="menuitem" tabindex="-1">"#,
        r#"<span class="dropdown-item-label">Preferences</span></div>"#,
    );

    let item = rsx! {
        <DropdownItem checkbox_adjacent=true submenu_adjacent=true>
            <DropdownItemLabel>"Preferences"</DropdownItemLabel>
        </DropdownItem>
    };
    assert_eq!(item.render().as_inner(), &expected);
}

#[test]
fn additional_attributes() {
    let expected = dropdown(
        r#"id="the-dropdown" class="dropdown test""#,
        r#"data-placement="bottom-start""#,
        "",
    );

    let dropdown = Dropdown::builder().id("the-dropdown").class("test");
    assert_eq!(dropdown.render().as_inner(), &expected);
}

#[test]
fn context_menu() {
    // A dropdown without a trigger: it opens as a context menu only.
    let expected = dropdown(
        r#"id="file-menu" class="dropdown""#,
        r#"data-placement="bottom-start""#,
        &menu(concat!(
            r#"<div class="dropdown-item neutral" role="menuitem" tabindex="-1" data-value="open">"#,
            r#"<span class="dropdown-item-label">Open</span></div>"#,
        )),
    );

    let dropdown = rsx! {
        <Dropdown id="file-menu">
            <DropdownMenu>
                <DropdownItem value="open">
                    <DropdownItemLabel>"Open"</DropdownItemLabel>
                </DropdownItem>
            </DropdownMenu>
        </Dropdown>
    };
    assert_eq!(dropdown.render().as_inner(), &expected);

    // The area names the dropdown by its id.
    let area = rsx! {
        <Button attrs=(attrs![CONTEXT_MENU_ATTR = &"file-menu"])>"A file"</Button>
    };
    assert!(area.render().as_inner().contains(r#" data-context-menu="file-menu""#));
}

#[test]
fn item_link() {
    let expected = concat!(
        r#"<div class="dropdown-item neutral" role="menuitem" tabindex="-1" data-value="docs">"#,
        r#"<a class="dropdown-item-link" href="/docs" tabindex="-1" aria-hidden="true"></a>"#,
        r#"<span class="dropdown-item-label">Docs</span></div>"#,
    );

    let label = rsx! { <DropdownItemLabel>"Docs"</DropdownItemLabel> };
    let item = DropdownItem::builder().value("docs").href("/docs").children(&label);
    assert_eq!(item.render().as_inner(), &expected);

    let item = rsx! {
        <DropdownItem value="docs" href="/docs">
            <DropdownItemLabel>"Docs"</DropdownItemLabel>
        </DropdownItem>
    };
    assert_eq!(item.render().as_inner(), &expected);

    let expected = concat!(
        r#"<div class="dropdown-item neutral" role="menuitem" tabindex="-1">"#,
        r#"<a class="dropdown-item-link" href="https://example.com/report.pdf" target="_blank""#,
        r#" download="report.pdf" rel="noopener" tabindex="-1" aria-hidden="true"></a>"#,
        r#"<span class="dropdown-item-label">Report</span></div>"#,
    );

    let item = rsx! {
        <DropdownItem href="https://example.com/report.pdf" target=Blank rel="noopener" download="report.pdf">
            <DropdownItemLabel>"Report"</DropdownItemLabel>
        </DropdownItem>
    };
    assert_eq!(item.render().as_inner(), &expected);
}

#[test]
fn item_link_with_submenu() {
    // An item with a submenu never navigates, so it renders no link
    let item = rsx! { <DropdownItem submenu=true href="/docs"/> }.render().into_inner();
    assert!(!item.contains("dropdown-item-link"), "{item}");
    assert!(!item.contains("href"), "{item}");
}
