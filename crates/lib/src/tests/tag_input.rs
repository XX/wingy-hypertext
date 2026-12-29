use hypertext::{RenderableExt, rsx};

use crate::component::tag_input::{TagInput, split_tags};

fn render(renderable: impl hypertext::Renderable) -> String {
    renderable.render().into_inner()
}

#[test]
fn splitting() {
    assert_eq!(split_tags("Rust, CSS ,, HTML", ","), ["Rust", "CSS", "HTML"]);
    assert_eq!(split_tags("a;b,c", ",;"), ["a", "b", "c"]);
    // Without a delimiter the value is split by commas
    assert_eq!(split_tags("a, b", ""), ["a", "b"]);
    assert!(split_tags("  ", ",").is_empty());
}

#[test]
fn default() {
    let markup = render(rsx! { <TagInput/> });
    assert!(
        markup.starts_with(r#"<div class="tag-input form-control blank outlined" data-delimiter=",">"#),
        "{markup}"
    );
    assert!(markup.contains(r#"<div class="tag-input-box">"#));
    assert!(markup.contains(r#"<div class="tags" role="list"></div>"#));
    assert!(markup.contains(r#"<input class="control" type="text" autocomplete="off">"#));
    assert!(markup.contains(r#"<div class="tag-input-values" hidden></div>"#));
    assert!(!markup.contains("clear-button"));
}

#[test]
fn initial_tags() {
    let markup = render(rsx! { <TagInput name="skills" value="Rust, CSS" label="Skills" hint="Press Enter"/> });
    assert!(
        markup.starts_with(r#"<div class="tag-input form-control outlined" data-delimiter=",">"#),
        "{markup}"
    );
    assert!(markup.contains(r#"<label class="label">Skills</label>"#));
    assert!(markup.contains(r#"<div class="tag-input-box has-tags">"#));
    assert!(markup.contains(r#"role="listitem" tabindex="-1" data-value="Rust""#));
    assert!(markup.contains(r#"<span class="tag-content">CSS</span>"#));
    assert!(markup.contains(concat!(
        r#"<div class="tag-input-values" data-name="skills" hidden>"#,
        r#"<input type="hidden" name="skills" value="Rust">"#,
        r#"<input type="hidden" name="skills" value="CSS"></div>"#,
    )));
    assert!(markup.contains(r#"<small class="hint">Press Enter</small>"#));
    // The validity anchor is filled while there are tags
    assert!(markup.contains(
        r#"class="tag-input-validity" type="text" tabindex="-1" autocomplete="off" aria-hidden="true" value="1""#
    ));
}

#[test]
fn limits_and_flags() {
    let markup = render(rsx! {
        <TagInput value="a,b" max_tags=2 min_tags=1 allow_duplicates=true required=true placeholder="Add" with_clear=true/>
    });
    assert!(
        markup.contains(r#"data-max-tags="2" data-min-tags="1" data-allow-duplicates="" data-placeholder="Add""#),
        "{markup}"
    );
    // At the limit the text box takes no more, and shows no placeholder
    assert!(
        markup.contains(r#"<input class="control" type="text" readonly="true" autocomplete="off">"#),
        "{markup}"
    );
    assert!(markup.contains("required"));
    assert!(
        markup.contains(r#"class="clear-button unstyled-button" type="button" tabindex="-1" aria-label="Clear entry""#)
    );
}

#[test]
fn readonly_and_disabled() {
    let markup = render(rsx! { <TagInput value="a" readonly=true with_clear=true/> });
    assert!(markup.contains("readonly=\"true\""));
    assert!(!markup.contains("tag-remove"));
    assert!(!markup.contains("clear-button"));
    assert!(!markup.contains("tag-input-help"));

    let markup = render(rsx! { <TagInput value="a" name="t" disabled=true/> });
    assert!(
        markup.contains(r#"<input type="hidden" name="t" value="a" disabled="true">"#),
        "{markup}"
    );
}

#[test]
fn texts() {
    let markup = render(rsx! { <TagInput value="a" with_clear=true/> });
    assert!(markup.contains("Press Backspace or Delete to remove this tag."));
    assert!(markup.contains(r#"aria-label="Remove""#));

    let markup = render(rsx! {
        <TagInput value="a" with_clear=true clear_label="Очистить" remove_label="Удалить" tag_help="Удаление: Backspace"/>
    });
    assert!(markup.contains(r#"aria-label="Очистить""#));
    assert!(markup.contains(r#"aria-label="Удалить""#));
    assert!(markup.contains(r#"data-remove-label="Удалить""#));
    assert!(markup.contains("Удаление: Backspace"));
}
