use hypertext::prelude::{GlobalAttributes, hypertext_elements};
use hypertext::{Renderable, rsx};
use js_sys::Reflect;
use wasm_bindgen::JsCast;
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::access::CastToElement;
use web_sys::{Event, HtmlInputElement};
use wingy_hypertext::appearance::Appearance::*;
use wingy_hypertext::attributes::CommonAttributeSetters;
use wingy_hypertext::attrs;
use wingy_hypertext::class::{CLUSTER, GAP_S, SIZE_LARGE, SIZE_MEDIUM, SIZE_SMALL};
use wingy_hypertext::component::button::Button;
use wingy_hypertext::component::head::Head;
use wingy_hypertext::component::head::HeadLevel::*;
use wingy_hypertext::component::tag_input::TagInput;
use wingy_hypertext::layout::code_example::{CodeExample, CodeExampleButton, CodeExamplePreview, CodeExampleSource};
use wingy_hypertext_web::util::event;

pub fn overview() -> impl Renderable {
    rsx! {
        <Head level=H1>"Tag Input"</Head>
        <p>"Tag inputs collect a list of short values, such as keywords, email addresses, or labels, as removable "
            "tags. Type and press Enter or a delimiter to add a tag; each tag is submitted as its own form value."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Skills" name="skills" value="Rust, CSS" placeholder="Add a skill"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Skills" name="skills" value="Rust, CSS" placeholder="Add a skill"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H2 id="examples" anchor=true>
            "Examples"
        </Head>

        <Head level=H3 id="hint" anchor=true>
            "Hint"
        </Head>
        <p>"Add descriptive help text with the "<code>"hint"</code>" attribute."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Recipients" hint="Press Enter or type a comma after each address."/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Recipients" hint="Press Enter or type a comma after each address."/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="initial-value" anchor=true>
            "Initial Value"
        </Head>
        <p>"Set the "<code>"value"</code>" attribute to a delimiter-separated string. The tags are rendered on the server, each with a hidden input, so the value is submitted without the client."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Topics" name="topics" value="design, engineering, product"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Topics" name="topics" value="design, engineering, product"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="delimiter" anchor=true>
            "Delimiter"
        </Head>
        <p>"Each character of "<code>"delimiter"</code>" turns typed text into a tag, and pasted text is split by the same characters. With an empty string only Enter adds a tag."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Commas and semicolons" delimiter=",;"/>
                <br/>
                <TagInput label="Enter only" delimiter="" hint="Commas are part of the tag here."/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Commas and semicolons" delimiter=",;"/>
                    <br/>
                    <TagInput label="Enter only" delimiter="" hint="Commas are part of the tag here."/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="clearable" anchor=true>
            "Clearable"
        </Head>
        <p>"Add "<code>"with_clear"</code>" to show a button that removes all tags."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Tags" value="one, two, three" with_clear=true/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Tags" value="one, two, three" with_clear=true/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="max-tags" anchor=true>
            "Max Tags"
        </Head>
        <p>"Use "<code>"max_tags"</code>" to limit the number of tags. Once it is reached, the text box takes no more."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Pick up to three" max_tags=3 value="red, green"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Pick up to three" max_tags=3 value="red, green"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="duplicates" anchor=true>
            "Allowing Duplicates"
        </Head>
        <p>"A tag that is already there is refused, and the existing one shakes. Add "<code>"allow_duplicates"</code>" to accept it."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Unique" value="a, b"/>
                <br/>
                <TagInput label="Duplicates allowed" value="a, b" allow_duplicates=true/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Unique" value="a, b"/>
                    <br/>
                    <TagInput label="Duplicates allowed" value="a, b" allow_duplicates=true/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="appearance" anchor=true>
            "Appearance"
        </Head>
        <p>"Use the "<code>"appearance"</code>" attribute to change the look of the box."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput appearance=Outlined value="outlined"/>
                <br/>
                <TagInput appearance=Filled value="filled"/>
                <br/>
                <TagInput appearance=FilledOutlined value="filled-outlined"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput appearance=Outlined value="outlined"/>
                    <br/>
                    <TagInput appearance=Filled value="filled"/>
                    <br/>
                    <TagInput appearance=FilledOutlined value="filled-outlined"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="pill" anchor=true>
            "Pill"
        </Head>
        <p>"Use the "<code>"pill"</code>" attribute for a rounded box and rounded tags."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput pill=true value="one, two"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput pill=true value="one, two"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="size" anchor=true>
            "Size"
        </Head>
        <p>"Use the size classes to change the size."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput class=SIZE_SMALL value="small"/>
                <br/>
                <TagInput class=SIZE_MEDIUM value="medium"/>
                <br/>
                <TagInput class=SIZE_LARGE value="large"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput class=SIZE_SMALL value="small"/>
                    <br/>
                    <TagInput class=SIZE_MEDIUM value="medium"/>
                    <br/>
                    <TagInput class=SIZE_LARGE value="large"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="disabled" anchor=true>
            "Disabled"
        </Head>
        <p>"A disabled tag input can't be changed and submits nothing."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Disabled" value="one, two" disabled=true/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Disabled" value="one, two" disabled=true/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="readonly" anchor=true>
            "Readonly"
        </Head>
        <p>"A readonly tag input keeps its tags and submits them, but they can't be added or removed."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput label="Readonly" value="one, two" readonly=true/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput label="Readonly" value="one, two" readonly=true/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="validation" anchor=true>
            "Validation"
        </Head>
        <p>"Use "<code>"required"</code>" to ask for at least one tag, and "<code>"min_tags"</code>" for more. The form below prints what it would submit."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <form class="tag-input-form-demo">
                    <TagInput label="Skills" name="skills" required=true min_tags=2 hint="At least two."/>
                    <div class=(CLUSTER, " ", GAP_S) style="margin-block-start: 1em">
                        <Button appearance=Filled attrs=(attrs!["type" = &"submit"])>"Submit"</Button>
                        <Button appearance=Outlined attrs=(attrs!["type" = &"reset"])>"Reset"</Button>
                    </div>
                    <p class="tag-input-demo-output">"Nothing submitted yet"</p>
                </form>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <form>
                        <TagInput label="Skills" name="skills" required=true min_tags=2 hint="At least two."/>
                        <Button appearance=Filled attrs=(attrs!["type" = &"submit"])>"Submit"</Button>
                        <Button appearance=Outlined attrs=(attrs!["type" = &"reset"])>"Reset"</Button>
                    </form>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="rejecting" anchor=true>
            "Rejecting Tags"
        </Head>
        <p>"Before text becomes a tag, the control emits a cancelable "<code>"wg-create"</code>" event with the text as "<code>"detail.inputValue"</code>". The input below takes only tags without spaces."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <TagInput class="tag-input-reject-demo" label="No spaces" hint="Try \"two words\"."/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <TagInput class="no-spaces" label="No spaces"/>

                    // document.addEventListener("wg-create", event => {
                    //     if (event.detail.inputValue.includes(" ")) event.preventDefault();
                    // });
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>
    }
}

/// One-time wiring for the demos of the page.
pub fn listen_tag_input_overview() {
    let document = dom::existing::document();

    document.add_steady_event_listener(event::CREATE, |event| {
        reject_spaces(&event);
    });
    document.add_steady_event_listener("submit", |event| {
        report_submit(&event);
    });
}

fn reject_spaces(event: &Event) -> Option<()> {
    let target = event.target()?.maybe_into_element()?;
    if !target.class_list().contains("tag-input-reject-demo") {
        return None;
    }
    let detail = Reflect::get(event, &"detail".into()).ok()?;
    let value = Reflect::get(&detail, &"inputValue".into()).ok()?.as_string()?;
    if value.contains(' ') {
        event.prevent_default();
    }
    Some(())
}

fn report_submit(event: &Event) -> Option<()> {
    let form = event.target()?.maybe_into_element()?;
    if !form.class_list().contains("tag-input-form-demo") {
        return None;
    }
    event.prevent_default();

    let submitted = dom::existing::select_all_elements_from(&form, "input[name]")
        .filter_map(|input| input.dyn_into::<HtmlInputElement>().ok())
        .filter(|input| !input.disabled())
        .map(|input| format!("{}={}", input.name(), input.value()))
        .collect::<Vec<_>>()
        .join(", ");

    let output = form.query_selector(".tag-input-demo-output").ok()??;
    output.set_text_content(Some(&format!("Submitted: {submitted}")));

    Some(())
}
