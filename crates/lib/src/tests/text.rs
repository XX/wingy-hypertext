use hypertext::{RenderableExt, rsx};

use crate::component::copy_button::CopyButton;
use crate::component::file_input::FileInput;
use crate::component::select::Select;
use crate::component::slider::Slider;
use crate::component::tag::Tag;
use crate::layout::code_example::CodeExampleButton;
use crate::layout::dialog::{DialogHeader, DialogHeaderActions};
use crate::layout::drawer::DrawerHeader;
use crate::layout::page::PageNavigationToggle;

fn render(renderable: impl hypertext::Renderable) -> String {
    renderable.render().into_inner()
}

#[test]
fn button_names_default_to_english() {
    assert!(render(rsx! { <Tag with_remove=true>"A"</Tag> }).contains(r#"aria-label="Remove""#));
    assert!(render(rsx! { <DialogHeader>"A"</DialogHeader> }).contains(r#"aria-label="Close""#));
    assert!(render(rsx! { <DrawerHeader>"A"</DrawerHeader> }).contains(r#"aria-label="Close""#));
    assert!(render(rsx! { <Select with_clear=true/> }).contains(r#"aria-label="Clear entry""#));
    assert!(render(rsx! { <FileInput/> }).contains(r#"aria-label="Remove file""#));
    assert!(render(rsx! { <PageNavigationToggle/> }).contains(r#"aria-label="Open navigation""#));

    let buttons = render(rsx! { <CodeExampleButton color_scheme=true direction=true/> });
    assert!(buttons.contains(r#"title="Toggle color scheme" aria-label="Toggle color scheme""#));
    assert!(buttons.contains(r#"title="Toggle text direction" aria-label="Toggle text direction""#));
}

#[test]
fn button_names_are_replaced() {
    assert!(
        render(rsx! { <Tag with_remove=true remove_label="Удалить">"A"</Tag> }).contains(r#"aria-label="Удалить""#)
    );
    assert!(
        render(rsx! { <DialogHeader close_label="Закрыть">"A"</DialogHeader> }).contains(r#"aria-label="Закрыть""#)
    );
    assert!(render(rsx! { <DialogHeaderActions close_label="Закрыть"/> }).contains(r#"aria-label="Закрыть""#));
    assert!(
        render(rsx! { <DrawerHeader close_label="Закрыть">"A"</DrawerHeader> }).contains(r#"aria-label="Закрыть""#)
    );
    assert!(render(rsx! { <PageNavigationToggle label="Меню"/> }).contains(r#"aria-label="Меню""#));

    let buttons = render(rsx! {
        <CodeExampleButton color_scheme=true direction=true color_scheme_label="Тема" direction_label="Направление"/>
    });
    assert!(buttons.contains(r#"title="Тема" aria-label="Тема""#));
    assert!(buttons.contains(r#"title="Направление" aria-label="Направление""#));
}

#[test]
fn slider_thumb_names() {
    let slider = render(rsx! { <Slider range=(20.0..=60.0)/> });
    assert!(slider.contains(r#"aria-label="Minimum value""#));
    assert!(slider.contains(r#"aria-label="Maximum value""#));

    let slider = render(rsx! { <Slider range=(20.0..=60.0) label="Price"/> });
    assert!(slider.contains(r#"aria-label="Price (minimum value)""#));
    assert!(slider.contains(r#"aria-label="Price (maximum value)""#));

    let slider = render(rsx! { <Slider range=(20.0..=60.0) label="Цена" min_label="от" max_label="до"/> });
    assert!(slider.contains(r#"aria-label="Цена (от)""#));
    assert!(slider.contains(r#"aria-label="Цена (до)""#));
}

#[test]
fn no_text_of_the_client_is_rendered() {
    // What is said as things change is up to the listeners of the events
    for markup in [
        render(rsx! { <Select multiple=true with_clear=true/> }),
        render(rsx! { <FileInput/> }),
        render(rsx! { <CopyButton/> }),
    ] {
        assert!(!markup.contains("data-text-"), "{markup}");
    }

    let select = render(rsx! { <Select with_clear=true clear_label="Очистить"/> });
    assert!(select.contains(r#"aria-label="Очистить""#));

    let file_input = render(rsx! { <FileInput remove_label="Удалить файл"/> });
    assert!(file_input.contains(r#"aria-label="Удалить файл""#));
}
