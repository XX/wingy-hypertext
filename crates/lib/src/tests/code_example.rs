use hypertext::prelude::{GlobalAttributes, hypertext_elements};
use hypertext::{Lazy, Renderable, RenderableExt, rsx};
use iconic::{fontawesome, fontawesome_ext};

use crate::attributes::CommonAttributeSetters;
use crate::component::badge::Badge;
use crate::layout::code_example::{CodeExample, CodeExampleButton, CodeExamplePreview, CodeExampleSource};

#[test]
fn default() {
    let code_example_markup = r#"<div class="code-example"></div>"#;

    let code_example = CodeExample::builder();
    assert_eq!(code_example.render().as_inner(), code_example_markup);

    let code_example = rsx! { <CodeExample></CodeExample> };
    assert_eq!(code_example.render().as_inner(), code_example_markup);

    let code_example_preview_markup =
        r#"<div class="code-example-preview"><div class="code-example-content"></div></div>"#;

    let code_example_preview = CodeExamplePreview::builder();
    assert_eq!(code_example_preview.render().as_inner(), code_example_preview_markup);

    let code_example_preview = rsx! { <CodeExamplePreview></CodeExamplePreview> };
    assert_eq!(code_example_preview.render().as_inner(), code_example_preview_markup);

    let code_example_source_markup = r#"<div class="code-example-source"><pre></pre></div>"#;

    let code_example_source = CodeExampleSource::builder();
    assert_eq!(code_example_source.render().as_inner(), code_example_source_markup);

    let code_example_source = rsx! { <CodeExampleSource></CodeExampleSource> };
    assert_eq!(code_example_source.render().as_inner(), code_example_source_markup);

    let code_example_button_markup = format!(
        r#"
            <div class="code-example-buttons">
                <button class="code-example-toggle unstyled-button" type="button"> 
                    <span class="icon">{}</span>
                </button>
            </div>
        "#,
        fontawesome_ext::regular::ChevronDown.render().as_inner()
    )
    .lines()
    .map(str::trim_start)
    .collect::<String>();

    let code_example_button = CodeExampleButton::builder();
    assert_eq!(code_example_button.render().as_inner(), &code_example_button_markup);

    let code_example_button = rsx! { <CodeExampleButton></CodeExampleButton> };
    assert_eq!(code_example_button.render().as_inner(), &code_example_button_markup);
}

#[test]
fn empty() {
    let code_example_markup = format!(
        r#"
            <div class="code-example">
                <div class="code-example-preview">
                    <div class="code-example-content"></div>
                </div>
                <div class="code-example-source">
                    <pre></pre>
                </div>
                <div class="code-example-buttons">
                    <button class="code-example-toggle unstyled-button" type="button"> 
                        <span class="icon">{}</span>
                    </button>
                </div>
            </div>
        "#,
        fontawesome_ext::regular::ChevronDown.render().as_inner()
    )
    .lines()
    .map(str::trim_start)
    .collect::<String>();

    let code_example = rsx! {
        <CodeExample>
            <CodeExamplePreview>
            </CodeExamplePreview>
            <CodeExampleSource>
            </CodeExampleSource>
            <CodeExampleButton></CodeExampleButton>
        </CodeExample>
    };
    assert_eq!(code_example.render().as_inner(), &code_example_markup);
}

#[test]
fn attributes() {
    let code_example_markup = format!(
        r#"
            <div class="code-example open">
                <div id="preview" class="code-example-preview">
                    <div class="code-example-content"></div>
                    <div class="code-example-resizer">
                        <span class="icon">{}</span>
                    </div>
                </div>
                <div id="source" class="code-example-source code">
                    <pre id="source-code-block">
                        <button class="button neutral plain copy-button wa-dark" data-action="copy" data-action-args="{{&quot;from&quot;:&quot;source-code-block&quot;}}">
                            <span class="icon copy-button-copy">{}</span>
                            <span class="icon copy-button-success" hidden>{}</span>
                            <span class="icon copy-button-error" hidden>{}</span>
                        </button>
                    </pre>
                </div>
                <div class="code-example-buttons toggle" style="color: red">
                    <button class="code-example-toggle unstyled-button" type="button"> 
                        <span class="icon">{}</span>
                    </button>
                </div>
            </div>
        "#,
        fontawesome_ext::regular::GripLinesVertical.render().as_inner(),
        fontawesome::regular::Copy.render().as_inner(),
        fontawesome::solid::Check.render().as_inner(),
        fontawesome::solid::Xmark.render().as_inner(),
        fontawesome_ext::regular::ChevronDown.render().as_inner(),
    )
    .lines()
    .map(str::trim_start)
    .collect::<String>();

    let chldren = Lazy::dangerously_create(|buffer| {
        CodeExamplePreview::builder()
            .resize(true)
            .id("preview")
            .render_to(buffer);
        CodeExampleSource::builder()
            .id("source")
            .class("code")
            .copy_button(true)
            .render_to(buffer);
        CodeExampleButton::builder()
            .class("toggle")
            .style("color: red")
            .render_to(buffer);
    });
    let code_example = CodeExample::builder().open(true).children(&chldren);
    assert_eq!(code_example.render().as_inner(), &code_example_markup);

    let code_example = rsx! {
        <CodeExample open=true>
            <CodeExamplePreview resize=true id="preview">
            </CodeExamplePreview>
            <CodeExampleSource id="source" class="code" copy_button=true>
            </CodeExampleSource>
            <CodeExampleButton class="toggle" style="color: red">
            </CodeExampleButton>
        </CodeExample>
    };
    assert_eq!(code_example.render().as_inner(), &code_example_markup);
}

#[test]
fn children() {
    let code_example_markup = format!(
        r#"
        <div class="code-example">
            <div class="code-example-preview">
                <div class="code-example-content">
                    <div class="badge neutral accent">Badge</div>
                </div>
                <div class="code-example-resizer">
                    <span class="icon">{}</span>
                </div>
            </div>
            <div class="code-example-source">
                <pre>
                    <code class="language-html">
                        &lt;Badge&gt;"Badge"&lt;/Badge&gt;
                    </code>
                </pre>
            </div>
            <div class="code-example-buttons">
                <button class="code-example-toggle unstyled-button" type="button">Code 
                    <span class="icon">{}</span>
                </button>
            </div>
        </div>
    "#,
        fontawesome_ext::regular::GripLinesVertical.render().as_inner(),
        fontawesome_ext::regular::ChevronDown.render().as_inner(),
    )
    .lines()
    .map(str::trim_start)
    .collect::<String>();

    let preview = rsx!(<Badge>"Badge"</Badge>);
    let source = rsx! {
        <code class="language-html">
            r#"<Badge>"Badge"</Badge>"#
        </code>
    };
    let children = Lazy::dangerously_create(|buffer| {
        CodeExamplePreview::builder()
            .resize(true)
            .children(&preview)
            .render_to(buffer);
        CodeExampleSource::builder().children(&source).render_to(buffer);
        CodeExampleButton::builder().children(&"Code").render_to(buffer);
    });
    let code_example = CodeExample::builder().children(&children);
    assert_eq!(code_example.render().as_inner(), &code_example_markup);

    let code_example = rsx! {
        <CodeExample>
            <CodeExamplePreview resize=true>
                <Badge>"Badge"</Badge>
            </CodeExamplePreview>
            <CodeExampleSource>
                <code class="language-html">
                    r#"<Badge>"Badge"</Badge>"#
                </code>
            </CodeExampleSource>
            <CodeExampleButton>"Code"</CodeExampleButton>
        </CodeExample>
    };
    assert_eq!(code_example.render().as_inner(), &code_example_markup);

    let badge = rsx! { <Badge>"Badge"</Badge> };
    let code = r#"<Badge>"Badge"</Badge>"#;
    let code_example = rsx! {
        <CodeExample>
            <CodeExamplePreview resize=true>
                (badge)
            </CodeExamplePreview>
            <CodeExampleSource>
                <code class="language-html">
                    (code)
                </code>
            </CodeExampleSource>
            <CodeExampleButton>"Code"</CodeExampleButton>
        </CodeExample>
    };
    assert_eq!(code_example.render().as_inner(), &code_example_markup);
}

#[test]
fn color_scheme() {
    let code_example_button_markup = format!(
        r#"
            <div class="code-example-buttons">
                <button class="code-example-toggle unstyled-button" type="button">Code 
                    <span class="icon">{}</span>
                </button>
                <button class="code-example-theme unstyled-button" type="button" title="Toggle color scheme" aria-label="Toggle color scheme">
                    <span class="icon code-example-theme-light">{}</span>
                    <span class="icon code-example-theme-dark">{}</span>
                </button>
            </div>
        "#,
        fontawesome_ext::regular::ChevronDown.render().as_inner(),
        fontawesome_ext::regular::SunBright.render().as_inner(),
        fontawesome_ext::regular::MoonStars.render().as_inner(),
    )
    .lines()
    .map(str::trim_start)
    .collect::<String>();

    let label = rsx!("Code");
    let code_example_button = CodeExampleButton::builder().color_scheme(true).children(&label);
    assert_eq!(code_example_button.render().as_inner(), &code_example_button_markup);

    let code_example_button = rsx! { <CodeExampleButton color_scheme=true>"Code"</CodeExampleButton> };
    assert_eq!(code_example_button.render().as_inner(), &code_example_button_markup);
}

#[test]
fn direction() {
    let code_example_button_markup = format!(
        r#"
            <div class="code-example-buttons">
                <button class="code-example-toggle unstyled-button" type="button">Code 
                    <span class="icon">{}</span>
                </button>
                <button class="code-example-dir unstyled-button" type="button" title="Toggle text direction" aria-label="Toggle text direction">
                    <span class="icon code-example-dir-ltr">{}</span>
                    <span class="icon code-example-dir-rtl">{}</span>
                </button>
            </div>
        "#,
        fontawesome_ext::regular::ChevronDown.render().as_inner(),
        fontawesome_ext::regular::AlignLeft.render().as_inner(),
        fontawesome_ext::regular::AlignRight.render().as_inner(),
    )
    .lines()
    .map(str::trim_start)
    .collect::<String>();

    let label = rsx!("Code");
    let code_example_button = CodeExampleButton::builder().direction(true).children(&label);
    assert_eq!(code_example_button.render().as_inner(), &code_example_button_markup);

    let code_example_button = rsx! { <CodeExampleButton direction=true>"Code"</CodeExampleButton> };
    assert_eq!(code_example_button.render().as_inner(), &code_example_button_markup);
}
