use hypertext::{RenderableExt, rsx};

use crate::component::copy_button::CopyButton;
use crate::component::file_input::{FileInput, FileInputTexts};
use crate::component::select::{Select, SelectTexts};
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
fn client_texts_are_rendered_only_when_set() {
    // The defaults are known to the client, so nothing is rendered for them
    for markup in [
        render(rsx! { <Select multiple=true with_clear=true/> }),
        render(rsx! { <FileInput/> }),
        render(rsx! { <CopyButton/> }),
    ] {
        assert!(!markup.contains("data-text-"), "{markup}");
    }

    let texts = SelectTexts {
        clear: Some("Очистить".into()),
        cleared: Some("Выбор очищен".into()),
        removed: Some("{} удалён".into()),
        selected_one: Some("Выбран 1 вариант".into()),
        selected_many: Some("Выбрано вариантов: {}".into()),
    };
    let select = render(rsx! { <Select multiple=true with_clear=true texts=(texts.clone())/> });
    assert!(select.contains(r#"aria-label="Очистить""#));
    assert!(select.contains(r#"data-text-cleared="Выбор очищен""#));
    assert!(select.contains(r#"data-text-removed="{} удалён""#));
    assert!(select.contains(r#"data-text-selected-one="Выбран 1 вариант""#));
    assert!(select.contains(r#"data-text-selected-many="Выбрано вариантов: {}""#));

    let texts = FileInputTexts {
        remove: Some("Удалить файл".into()),
        added: Some("{} добавлен".into()),
        added_many: Some("Добавлено файлов: {}".into()),
        removed: Some("{} удалён".into()),
    };
    let file_input = render(rsx! { <FileInput texts=(texts.clone())/> });
    assert!(file_input.contains(r#"aria-label="Удалить файл""#));
    assert!(file_input.contains(r#"data-text-added="{} добавлен""#));
    assert!(file_input.contains(r#"data-text-added-many="Добавлено файлов: {}""#));
    assert!(file_input.contains(r#"data-text-removed="{} удалён""#));

    let copy_button = render(rsx! { <CopyButton copied_text="Скопировано" error_text="Ошибка"/> });
    assert!(copy_button.contains(r#"data-text-copied="Скопировано""#));
    assert!(copy_button.contains(r#"data-text-error="Ошибка""#));
}
