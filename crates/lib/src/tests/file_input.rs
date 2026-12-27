use hypertext::prelude::hypertext_elements;
use hypertext::{RenderableExt, rsx};
use iconic::{fontawesome, fontawesome_ext};

use crate::attributes::CommonAttributeSetters;
use crate::class::SIZE_SMALL;
use crate::component::file_input::Capture::*;
use crate::component::file_input::FileInput;
use crate::convert::format_bytes;

#[test]
fn default() {
    let file_input_markup = format!(
        r#"
            <div class="file-input form-control blank">
                <label class="file-input-dropzone">
                    <input class="control" type="file">
                    <span class="file-input-dropzone-icon icon">{}</span>
                    <span class="file-input-dropzone-text">Drop a file here or click to browse</span>
                </label>
                <div class="file-input-list" role="list"></div>
                <template>
                    <div class="file-input-file" role="listitem">
                        <span class="file-input-file-thumbnail">
                            <span class="file-input-file-icon icon">{}</span>
                        </span>
                        <span class="file-input-file-details">
                            <span class="file-input-file-name"></span>
                            <span class="file-input-file-size"></span>
                        </span>
                        <button class="file-input-file-remove unstyled-button" type="button" aria-label="Remove file">{}</button>
                    </div>
                </template>
            </div>
        "#,
        fontawesome_ext::regular::Upload.render().as_inner(),
        fontawesome::regular::File.render().as_inner(),
        fontawesome::solid::Xmark.render().as_inner(),
    )
    .lines()
    .map(str::trim_start)
    .collect::<String>();

    let file_input = FileInput::builder();
    assert_eq!(file_input.render().as_inner(), &file_input_markup);

    let file_input = rsx! { <FileInput/> };
    assert_eq!(file_input.render().as_inner(), &file_input_markup);
}

#[test]
fn control_attributes() {
    let file_input = FileInput::builder()
        .name("photo")
        .accept("image/*")
        .capture(Environment)
        .form("profile")
        .multiple(true)
        .disabled(true)
        .required(true)
        .class(SIZE_SMALL)
        .render();
    let markup = file_input.as_inner();

    assert!(markup.starts_with(r#"<div class="file-input form-control required disabled multiple blank size-small">"#));
    assert!(markup.contains(concat!(
        r#"<input class="control" type="file" name="photo" accept="image/*" capture="environment" form="profile""#,
        r#" multiple="true" disabled="true" required="true">"#
    )));
    assert!(markup.contains("Drop files here or click to browse"));
}

#[test]
fn label_and_hint() {
    let file_input = FileInput::builder().label("Profile photo").hint("PNG or JPG").render();
    let markup = file_input.as_inner();

    assert!(markup.contains(r#"<label class="label">Profile photo</label><label class="file-input-dropzone">"#));
    // The label is not tied to the control by markup, so the control repeats it
    assert!(markup.contains(r#"<input class="control" type="file" aria-label="Profile photo">"#));
    assert!(markup.ends_with(r#"</template><small class="hint">PNG or JPG</small></div>"#));
}

#[test]
fn custom_dropzone_content() {
    let file_input = rsx! {
        <FileInput>
            <strong>"Drag and drop your files here"</strong>
        </FileInput>
    }
    .render();
    let markup = file_input.as_inner();

    assert!(
        markup.contains(r#"<input class="control" type="file"><strong>Drag and drop your files here</strong></label>"#)
    );
    assert!(!markup.contains("file-input-dropzone-text"));
}

#[test]
fn bytes_format() {
    assert_eq!(format_bytes(0), "0 B");
    assert_eq!(format_bytes(999), "999 B");
    assert_eq!(format_bytes(1000), "1 kB");
    assert_eq!(format_bytes(1536), "1.54 kB");
    assert_eq!(format_bytes(12_345), "12.3 kB");
    assert_eq!(format_bytes(123_456), "123 kB");
    assert_eq!(format_bytes(1_500_000), "1.5 MB");
    assert_eq!(format_bytes(5_000_000_000), "5 GB");
}
