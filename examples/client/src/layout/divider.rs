use hypertext::prelude::{GlobalAttributes, hypertext_elements};
use hypertext::{Renderable, rsx};
use iconic::fontawesome;
use wingy_hypertext::appearance::Appearance::*;
use wingy_hypertext::attributes::CommonAttributeSetters;
use wingy_hypertext::class::{CLUSTER, FLEX_NOWRAP, ICON, STACK, TEXT_CENTER};
use wingy_hypertext::component::button::Button;
use wingy_hypertext::component::callout::Callout;
use wingy_hypertext::component::head::Head;
use wingy_hypertext::component::head::HeadLevel::*;
use wingy_hypertext::layout::card::{Card, CardBody};
use wingy_hypertext::layout::code_example::{CodeExample, CodeExampleButton, CodeExamplePreview, CodeExampleSource};
use wingy_hypertext::layout::divider::Divider;
use wingy_hypertext::layout::divider::DividerLabelPlacement::*;
use wingy_hypertext::orientation::Orientation::*;
use wingy_hypertext::variant::Variant::*;

pub fn overview() -> impl Renderable {
    rsx! {
        <Head level=H1>"Divider"</Head>
        <p>"Dividers visually separate or group adjacent elements with a horizontal or vertical line. "
            "Use them to establish rhythm and hierarchy within menus, toolbars, and layouts."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <Divider/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"<Divider/>"#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H2 id="examples" anchor=true>
            "Examples"
        </Head>

        <Head level=H3 id="width" anchor=true>
            "Width"
        </Head>
        <p>"Use the "<code>"--width"</code>" custom property to change the width of the divider."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <Divider style="--width: 4px;"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"<Divider style="--width: 4px;"/>"#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="color" anchor=true>
            "Color"
        </Head>
        <p>"Use the "<code>"--color"</code>" custom property to change the color of the divider."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <Divider style="--color: var(--wa-color-brand-fill-loud);"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"<Divider style="--color: var(--wa-color-brand-fill-loud);"/>"#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="spacing" anchor=true>
            "Spacing"
        </Head>
        <p>"Use the "<code>"--spacing"</code>
            " custom property to change the amount of space between the divider and its neighboring elements."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <div class=TEXT_CENTER>
                    "Above"
                    <Divider style="--spacing: 2rem;"/>
                    "Below"
                </div>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <div class=TEXT_CENTER>
                        "Above"
                        <Divider style="--spacing: 2rem;"/>
                        "Below"
                    </div>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="orientation" anchor=true>
            "Orientation"
        </Head>
        <p>"The default orientation for dividers is "<code>"Horizontal"</code>". Set the "
            <code>"orientation"</code>" attribute to "<code>"Vertical"</code>
            " to draw a vertical divider. The divider will span the full height of its Flexbox or CSS Grid container."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <div style="display: flex; align-items: center;">
                    "First"
                    <Divider orientation=Vertical/>
                    "Middle"
                    <Divider orientation=Vertical/>
                    "Last"
                </div>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <div style="display: flex; align-items: center;">
                        "First"
                        <Divider orientation=Vertical/>
                        "Middle"
                        <Divider orientation=Vertical/>
                        "Last"
                    </div>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>
        <Callout icon=(fontawesome::solid::CircleInfo)>
            "If your container isn't Flexbox or CSS Grid, you may need to set an explicit height for the divider."
        </Callout>
        <br />

        <Head level=H3 id="label" anchor=true>
            "Label"
        </Head>
        <p>"Pass children to show a label in the center of the divider. "
            "Labels separate alternatives, such as two ways to sign in."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <div class=STACK style="max-width: 20rem;">
                    <Button appearance=Filled variant=Brand>"Sign In with Email"</Button>
                    <Divider>"or"</Divider>
                    <Button appearance=Outlined>"Use a Passkey"</Button>
                </div>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <div class=STACK style="max-width: 20rem;">
                        <Button appearance=Filled variant=Brand>"Sign In with Email"</Button>
                        <Divider>"or"</Divider>
                        <Button appearance=Outlined>"Use a Passkey"</Button>
                    </div>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>
        <p>"Vertical dividers center the label, too."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <div class=(CLUSTER, " ", FLEX_NOWRAP)>
                    <Card class=TEXT_CENTER>
                        <CardBody><strong>"Tabs"</strong><br/>"One keystroke"</CardBody>
                    </Card>
                    <Divider orientation=Vertical>"vs"</Divider>
                    <Card class=TEXT_CENTER>
                        <CardBody><strong>"Spaces"</strong><br/>"Same everywhere"</CardBody>
                    </Card>
                </div>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <div class=(CLUSTER, " ", FLEX_NOWRAP)>
                        <Card class=TEXT_CENTER>
                            <CardBody><strong>"Tabs"</strong><br/>"One keystroke"</CardBody>
                        </Card>
                        <Divider orientation=Vertical>"vs"</Divider>
                        <Card class=TEXT_CENTER>
                            <CardBody><strong>"Spaces"</strong><br/>"Same everywhere"</CardBody>
                        </Card>
                    </div>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>
        <Callout icon=(fontawesome::solid::CircleInfo)>
            "The children of a separator are not announced by assistive devices, so the client names the divider by "
            "the text of its label. Set "<code>"aria_label"</code>" to name it in the markup itself, or to give it "
            "a name that reads differently from the label."
        </Callout>
        <br />

        <Head level=H3 id="label-placement" anchor=true>
            "Label Placement"
        </Head>
        <p>"Use the "<code>"label_placement"</code>" attribute to move the label toward either end of the divider: "
            <code>"Start"</code>" suits section labels that read like a heading on the line, "<code>"Center"</code>
            " (the default) alternatives such as \"or\" between two options, and "<code>"End"</code>
            " markers that trail content. The "<code>"--label-offset"</code>" custom property adds a line between "
            "the divider's edge and a "<code>"Start"</code>" or "<code>"End"</code>" label. It's "<code>"0"</code>
            " by default, so the label sits "<code>"--label-spacing"</code>" from the edge."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <Divider label_placement=Start>"Start"</Divider>
                <Divider label_placement=Center>"Center"</Divider>
                <Divider label_placement=End>"End"</Divider>
                <Divider label_placement=Start style="--label-offset: 4rem;">"Start, offset 4rem"</Divider>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <Divider label_placement=Start>"Start"</Divider>
                    <Divider label_placement=Center>"Center"</Divider>
                    <Divider label_placement=End>"End"</Divider>
                    <Divider label_placement=Start style="--label-offset: 4rem;">"Start, offset 4rem"</Divider>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="label-spacing" anchor=true>
            "Label Spacing"
        </Head>
        <p>"Use the "<code>"--label-spacing"</code>
            " custom property to change the amount of space between the label and the divider's lines."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <Divider>"Default"</Divider>
                <Divider style="--label-spacing: var(--wa-space-xl);">"Custom --label-spacing (xl)"</Divider>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <Divider>"Default"</Divider>
                    <Divider style="--label-spacing: var(--wa-space-xl);">"Custom --label-spacing (xl)"</Divider>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="decorative-labels" anchor=true>
            "Decorative Labels"
        </Head>
        <p>"Pass icons for a quiet break between sections, or place one at the "<code>"Start"</code>" or "
            <code>"End"</code>" to open or close a passage. Size and space them by targeting the "
            <code>".divider-label"</code>" element, and tint the line and the icon separately with the "
            <code>"--color"</code>" custom property and the label's "<code>"color"</code>
            ". Decorative labels don't need an accessible name."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <div class=STACK>
                    <Divider class="divider-flourish">
                        <span class=ICON>(fontawesome::solid::Star)</span>
                    </Divider>
                    <Divider class="divider-flourish divider-nature">
                        <span class=ICON>(fontawesome::solid::Seedling)</span>
                        <span class=ICON>(fontawesome::solid::Leaf)</span>
                        <span class=ICON>(fontawesome::solid::Tree)</span>
                    </Divider>
                    <Divider class="divider-flourish" label_placement=Start>
                        <span class=ICON>(fontawesome::solid::QuoteLeft)</span>
                    </Divider>
                    <Divider class="divider-flourish" label_placement=End>
                        <span class=ICON>(fontawesome::solid::QuoteRight)</span>
                    </Divider>
                </div>
                <style>"
                    .divider-flourish > .divider-label {
                        gap: var(--wa-space-xs);
                    }

                    .divider-nature {
                        --color: var(--wa-color-success-border-quiet);
                    }

                    .divider-nature > .divider-label {
                        color: var(--wa-color-success-on-quiet);
                    }
                "</style>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <div class=STACK>
                        <Divider class="divider-flourish">
                            <span class=ICON>(fontawesome::solid::Star)</span>
                        </Divider>
                        <Divider class="divider-flourish divider-nature">
                            <span class=ICON>(fontawesome::solid::Seedling)</span>
                            <span class=ICON>(fontawesome::solid::Leaf)</span>
                            <span class=ICON>(fontawesome::solid::Tree)</span>
                        </Divider>
                        <Divider class="divider-flourish" label_placement=Start>
                            <span class=ICON>(fontawesome::solid::QuoteLeft)</span>
                        </Divider>
                        <Divider class="divider-flourish" label_placement=End>
                            <span class=ICON>(fontawesome::solid::QuoteRight)</span>
                        </Divider>
                    </div>
                    <style>"
                        .divider-flourish > .divider-label {
                            gap: var(--wa-space-xs);
                        }

                        .divider-nature {
                            --color: var(--wa-color-success-border-quiet);
                        }

                        .divider-nature > .divider-label {
                            color: var(--wa-color-success-on-quiet);
                        }
                    "</style>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>
    }
}
