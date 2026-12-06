use hypertext::prelude::{GlobalAttributes, hypertext_elements};
use hypertext::{Renderable, rsx};
use iconic::fontawesome;
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::access::CastToElement;
use web_sys::Event;
use wingy_hypertext::appearance::Appearance::*;
use wingy_hypertext::attributes::CommonAttributeSetters;
use wingy_hypertext::attrs;
use wingy_hypertext::class::{
    CLUSTER, GAP_L, GAP_S, ICON, SIZE_EXTRA_LARGE, SIZE_EXTRA_SMALL, SIZE_LARGE, SIZE_MEDIUM, SIZE_SMALL, STACK,
};
use wingy_hypertext::component::button::Button;
use wingy_hypertext::component::file_input::Capture::*;
use wingy_hypertext::component::file_input::FileInput;
use wingy_hypertext::component::head::Head;
use wingy_hypertext::component::head::HeadLevel::*;
use wingy_hypertext::convert::format_bytes;
use wingy_hypertext::layout::code_example::{CodeExample, CodeExampleButton, CodeExamplePreview, CodeExampleSource};
use wingy_hypertext::layout::divider::Divider;
use wingy_hypertext::variant::Variant::*;
use wingy_hypertext_web::component::file_input::FileInputHandle;
use wingy_hypertext_web::util::event;

pub fn overview() -> impl Renderable {
    rsx! {
        <Head level=H1>"File Input"</Head>
        <p>"File inputs allow users to select one or more files from their device, using a dropzone that "
            "supports both click and drag-and-drop. The files are held by a native "
            <code>"<input type=\"file\">"</code>" inside the dropzone, so the file dialog, the form "
            "submission and the validation are native."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput label="Profile photo" hint="PNG or JPG, up to 5 MB."/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput label="Profile photo" hint="PNG or JPG, up to 5 MB."/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H2 id="examples" anchor=true>
            "Examples"
        </Head>

        <Head level=H3 id="label" anchor=true>
            "Label"
        </Head>
        <p>"Use the "<code>label</code>" property to give the file input an accessible label."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput label="Upload your resume"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput label="Upload your resume"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="hint" anchor=true>
            "Hint"
        </Head>
        <p>"Add a descriptive hint with the "<code>hint</code>" property."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput label="Profile photo" hint="Upload a photo to personalize your account."/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput label="Profile photo" hint="Upload a photo to personalize your account."/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="multiple" anchor=true>
            "Multiple"
        </Head>
        <p>"Set "<code>multiple</code>" to allow the file input to accept more than one file. Files picked or "
            "dropped later are added to the selection rather than replacing it, and a file that is already "
            "listed is not added twice. If the user drops a folder, all files within it are added."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput label="Upload documents" hint="You can select multiple files at once." multiple=true/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput label="Upload documents" hint="You can select multiple files at once." multiple=true/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="accepting-file-types" anchor=true>
            "Accepting File Types"
        </Head>
        <p>"Use the "<code>accept</code>" property to limit the file input to certain file types. Set it to a "
            "comma-separated string of "
            <a href="https://developer.mozilla.org/en-US/docs/Web/HTML/Element/input/file#unique_file_type_specifiers">
                "unique file type specifiers"
            </a>
            ". The file dialog applies it natively; dropped files that don't match are left out."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput
                    label="Upload an image"
                    hint="Only JPEG, PNG, GIF, and WebP images are allowed."
                    accept="image/jpeg, image/png, image/gif, image/webp"
                />
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput
                        label="Upload an image"
                        hint="Only JPEG, PNG, GIF, and WebP images are allowed."
                        accept="image/jpeg, image/png, image/gif, image/webp"
                    />
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>
        <p>"You can also use file extensions such as "<code>"accept=\".pdf, .doc, .docx\""</code>"."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput label="Upload a document" hint="PDF and Word documents only." accept=".pdf, .doc, .docx"/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput label="Upload a document" hint="PDF and Word documents only." accept=".pdf, .doc, .docx"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="capturing-from-a-camera" anchor=true>
            "Capturing from a Camera"
        </Head>
        <p>"On mobile devices, use the "<code>capture</code>" property to capture media directly from the "
            "device's camera or microphone instead of selecting an existing file: "<code>User</code>" for the "
            "front-facing camera, "<code>Environment</code>" for the rear-facing one. It is only used when "
            <code>accept</code>" includes an image, video, or audio type, and is ignored on desktop browsers."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput
                    label="Take a photo"
                    hint="Opens the rear-facing camera on supported mobile devices."
                    accept="image/*"
                    capture=Environment
                />
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput
                        label="Take a photo"
                        hint="Opens the rear-facing camera on supported mobile devices."
                        accept="image/*"
                        capture=Environment
                    />
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="disabled" anchor=true>
            "Disabled"
        </Head>
        <p>"Set "<code>disabled</code>" to disable the file input."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput label="Upload disabled" disabled=true/>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput label="Upload disabled" disabled=true/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="size" anchor=true>
            "Size"
        </Head>
        <p>"The file input follows its "<code>"size-*"</code>" class, like the other form controls."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <div class=(STACK, " ", GAP_L)>
                    <FileInput class=SIZE_EXTRA_SMALL label="Extra Small"/>
                    <FileInput class=SIZE_SMALL label="Small"/>
                    <FileInput class=SIZE_MEDIUM label="Medium"/>
                    <FileInput class=SIZE_LARGE label="Large"/>
                    <FileInput class=SIZE_EXTRA_LARGE label="Extra Large"/>
                </div>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput class=SIZE_EXTRA_SMALL label="Extra Small"/>
                    <FileInput class=SIZE_SMALL label="Small"/>
                    <FileInput class=SIZE_MEDIUM label="Medium"/>
                    <FileInput class=SIZE_LARGE label="Large"/>
                    <FileInput class=SIZE_EXTRA_LARGE label="Extra Large"/>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="custom-dropzone-content" anchor=true>
            "Custom Dropzone Content"
        </Head>
        <p>"The children of the file input replace the default content of the dropzone."</p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput label="Upload files" multiple=true>
                    <span class=ICON style="font-size: 2.5rem">(fontawesome::solid::CloudArrowUp)</span>
                    <strong>"Drag and drop your files here"</strong>
                    <span>"or click to browse"</span>
                </FileInput>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <FileInput label="Upload files" multiple=true>
                        <span class=ICON style="font-size: 2.5rem">(fontawesome::solid::CloudArrowUp)</span>
                        <strong>"Drag and drop your files here"</strong>
                        <span>"or click to browse"</span>
                    </FileInput>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="working-with-files" anchor=true>
            "Working with Files"
        </Head>
        <p>"On the client, "<code>"file_input::files"</code>" of "<code>"wingy-hypertext-web"</code>" returns the "
            "selected files and "<code>"file_input::set_files"</code>" replaces them, reporting the change with "
            "the "<code>input</code>" and "<code>change</code>" events of the control. The native control always "
            "holds the same files, so reading "<code>"control.files"</code>" works as well."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <div class="file-input-files-demo">
                    <FileInput
                        label="Select some files"
                        hint="Try the buttons below after selecting files."
                        multiple=true
                    />
                    <Divider/>
                    <div class=(CLUSTER, " ", GAP_S)>
                        <Button appearance=Filled variant=Neutral class="file-input-demo-reverse">
                            "Reverse Order"
                        </Button>
                        <Button appearance=Filled variant=Neutral class="file-input-demo-clear">"Clear All"</Button>
                        <Button appearance=Filled variant=Neutral class="file-input-demo-log">"Log Files"</Button>
                    </div>
                    <p class="file-input-demo-output">"Nothing logged yet"</p>
                </div>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-rust">r#"
                    use wingy_hypertext_web::component::file_input::{files, set_files};

                    // Reverse Order
                    let mut reversed = files(&file_input);
                    reversed.reverse();
                    set_files(&file_input, &reversed);

                    // Clear All
                    set_files(&file_input, &[]);

                    // Log Files
                    let names: Vec<String> = files(&file_input).iter().map(|file| file.name()).collect();
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="uploading-with-forms" anchor=true>
            "Uploading with Forms"
        </Head>
        <p>"When uploading files from a form, add "<code>"method=\"post\""</code>" and "
            <code>"enctype=\"multipart/form-data\""</code>" to the form so files are sent correctly to the server. "
            "The files are submitted by the native control under the "<code>name</code>" of the file input."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <form class="file-input-form-demo" method="post" enctype="multipart/form-data">
                    <FileInput name="documents" label="Select files to upload" multiple=true/>
                    <div class=(CLUSTER, " ", GAP_S) style="margin-block-start: 1em">
                        <Button attrs=(attrs!["type" = &"submit"])>"Upload"</Button>
                    </div>
                    <p class="file-input-demo-output">"Nothing submitted yet"</p>
                </form>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <form method="post" enctype="multipart/form-data">
                        <FileInput name="documents" label="Select files to upload" multiple=true/>
                        <Button attrs=(attrs!["type" = &"submit"])>"Upload"</Button>
                    </form>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="validation" anchor=true>
            "Validation"
        </Head>
        <p>"Set "<code>required</code>" to make file selection mandatory. Form submission will be blocked until "
            "a file is selected — the validation is the browser's own. Resetting the form clears the selection."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <form class="file-input-form-demo">
                    <FileInput name="file" label="Required file" hint="You must select a file to submit." required=true/>
                    <div class=(CLUSTER, " ", GAP_S) style="margin-block-start: 1em">
                        <Button attrs=(attrs!["type" = &"submit"])>"Submit"</Button>
                        <Button appearance=Filled variant=Neutral attrs=(attrs!["type" = &"reset"])>"Reset"</Button>
                    </div>
                    <p class="file-input-demo-output">"Nothing submitted yet"</p>
                </form>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-html">r#"
                    <form>
                        <FileInput name="file" label="Required file" hint="You must select a file to submit." required=true/>
                        <Button attrs=(attrs!["type" = &"submit"])>"Submit"</Button>
                        <Button appearance=Filled variant=Neutral attrs=(attrs!["type" = &"reset"])>"Reset"</Button>
                    </form>
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="custom-validity" anchor=true>
            "Custom Validity"
        </Head>
        <p>"Use the native "<code>"setCustomValidity()"</code>" of the control to set a custom error message. "
            "This will override standard validation and prevent form submission. Clear the error by passing an empty string."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <form class="file-input-form-demo file-input-validity-demo">
                    <FileInput name="file" label="Upload a small file" hint="Files must be smaller than 500 kB."/>
                    <div class=(CLUSTER, " ", GAP_S) style="margin-block-start: 1em">
                        <Button attrs=(attrs!["type" = &"submit"])>"Submit"</Button>
                        <Button appearance=Filled variant=Neutral attrs=(attrs!["type" = &"reset"])>"Reset"</Button>
                    </div>
                    <p class="file-input-demo-output">"Nothing submitted yet"</p>
                </form>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-rust">r#"
                    use wingy_hypertext_web::component::file_input::FileInputHandle;

                    // On the `change` event of the file input
                    let handle = FileInputHandle::from_element_with_control(file_input)?;
                    let too_large = handle.files().iter().any(|file| file.size() > 500_000.0);
                    handle.control.set_custom_validity(if too_large {
                        "One or more files exceed the 500 kB limit."
                    } else {
                        ""
                    });
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>

        <Head level=H3 id="styling-validation-states" anchor=true>
            "Styling Validation States"
        </Head>
        <p>"The validation state is the one of the native control, so it is styled with the native "
            <code>":user-valid"</code>" and "<code>":user-invalid"</code>" pseudo-classes through "
            <code>":has()"</code>". They only apply after the user has interacted with the control or attempted "
            "to submit the form."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <form class="file-input-form-demo file-input-validation-styles">
                    <FileInput name="file" label="Select a file" required=true/>
                    <div class=(CLUSTER, " ", GAP_S) style="margin-block-start: 1em">
                        <Button attrs=(attrs!["type" = &"submit"])>"Submit"</Button>
                        <Button appearance=Filled variant=Neutral attrs=(attrs!["type" = &"reset"])>"Reset"</Button>
                    </div>
                    <p class="file-input-demo-output">"Nothing submitted yet"</p>
                </form>
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-css">r#"
                    .file-input:has(.control:user-valid) .file-input-dropzone {
                      border-color: var(--wa-color-success-fill-loud);
                    }

                    .file-input:has(.control:user-invalid) .file-input-dropzone {
                      border-color: var(--wa-color-danger-fill-loud);
                    }
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>
        <p>"The file input also carries the "<code>blank</code>" class while no file is selected and the "
            <code>dragging</code>" class while files are dragged over the dropzone."
        </p>
        <CodeExample>
            <CodeExamplePreview resize=true>
                <FileInput
                    class="file-input-drag-styles"
                    label="Watch the dropzone grow while dragging"
                    multiple=true
                />
            </CodeExamplePreview>
            <CodeExampleSource copy_button=true>
                <code class="language-css">r#"
                    .file-input-drag-styles .file-input-dropzone {
                      transition: transform 0.2s ease;
                    }

                    .file-input-drag-styles.dragging .file-input-dropzone {
                      transform: scale(1.02);
                    }
                "#</code>
            </CodeExampleSource>
            <CodeExampleButton color_scheme=true direction=true>"Code"</CodeExampleButton>
        </CodeExample>
    }
}

/// One-time wiring for the demos of the page: the buttons working with the
/// selected files, the size limit set as a custom validity, and the forms
/// printing what they submit instead of leaving the page.
pub fn listen_file_input_overview() {
    let document = dom::existing::document();

    document.add_steady_event_listener("click", |event| {
        work_with_files(&event);
    });
    document.add_steady_event_listener(event::CHANGE, |event| {
        limit_size(&event);
    });
    document.add_steady_event_listener("submit", |event| {
        report_submit(&event);
    });
}

fn describe(handle: &FileInputHandle) -> String {
    let described = handle
        .files()
        .iter()
        .map(|file| format!("{} ({})", file.name(), format_bytes(file.size() as u64)))
        .collect::<Vec<_>>();

    if described.is_empty() {
        "no files".to_owned()
    } else {
        described.join(", ")
    }
}

fn work_with_files(event: &Event) -> Option<()> {
    let button = event.target()?.maybe_into_element()?.closest(".button").ok()??;
    let demo = button.closest(".file-input-files-demo").ok()??;
    let file_input = demo.query_selector(".file-input").ok()??;
    let handle = FileInputHandle::from_element_with_control(file_input)?;
    let classes = button.class_list();

    if classes.contains("file-input-demo-reverse") {
        let mut reversed = handle.files();
        reversed.reverse();
        handle.set_files(&reversed);
    } else if classes.contains("file-input-demo-clear") {
        handle.set_files(&[]);
    } else if classes.contains("file-input-demo-log") {
        let output = demo.query_selector(".file-input-demo-output").ok()??;
        output.set_text_content(Some(&format!("Selected files: {}", describe(&handle))));
    }

    Some(())
}

fn limit_size(event: &Event) -> Option<()> {
    const MAX_SIZE: f64 = 500_000.0;

    let control = event.target()?.maybe_into_element()?;
    control.closest(".file-input-validity-demo").ok()??;
    let file_input = control.closest(".file-input").ok()??;
    let handle = FileInputHandle::from_element_with_control(file_input)?;

    let too_large = handle.files().iter().any(|file| file.size() > MAX_SIZE);
    handle.control.set_custom_validity(if too_large {
        "One or more files exceed the 500 kB limit."
    } else {
        ""
    });

    Some(())
}

fn report_submit(event: &Event) -> Option<()> {
    let form = event.target()?.maybe_into_element()?;
    if !form.class_list().contains("file-input-form-demo") {
        return None;
    }
    event.prevent_default();

    let file_input = form.query_selector(".file-input").ok()??;
    let handle = FileInputHandle::from_element_with_control(file_input)?;

    let output = form.query_selector(".file-input-demo-output").ok()??;
    output.set_text_content(Some(&format!("Submitted: {}", describe(&handle))));

    Some(())
}
