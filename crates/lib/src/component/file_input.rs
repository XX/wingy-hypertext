use std::borrow::Cow;

use derive_more::{AsMut, AsRef};
use hypertext::prelude::{AriaAttributes, GlobalAttributes, hypertext_elements};
use hypertext::{Buffer, Renderable, rsx};
use iconic::{fontawesome, fontawesome_ext};
use strum::{AsRefStr, IntoStaticStr};
use wingy_hypertext_macros::{Props, const_str};

use crate::attributes::{CommonAttributeGetters, CommonAttrs};
use crate::class::{
    BLANK, CONTROL, DISABLED, FILE_INPUT, FILE_INPUT_DROPZONE, FILE_INPUT_DROPZONE_ICON, FILE_INPUT_DROPZONE_TEXT,
    FILE_INPUT_FILE, FILE_INPUT_FILE_DETAILS, FILE_INPUT_FILE_ICON, FILE_INPUT_FILE_NAME, FILE_INPUT_FILE_REMOVE,
    FILE_INPUT_FILE_SIZE, FILE_INPUT_FILE_THUMBNAIL, FILE_INPUT_LIST, FORM_CONTROL, HINT, ICON, LABEL, MULTIPLE,
    REQUIRED, UNSTYLED_BUTTON,
};
use crate::text;

/// Which camera or microphone a mobile device captures the media with. Mirrors
/// the native `capture` attribute, which only matters when `accept` names an
/// image, video or audio type.
#[derive(Copy, Clone, Debug, IntoStaticStr, AsRefStr, PartialEq, Eq)]
#[strum(const_into_str, serialize_all = "kebab-case")]
pub enum Capture {
    /// The front-facing camera or microphone.
    User,
    /// The rear-facing camera or microphone.
    Environment,
}

/// A dropzone for selecting files, by a click or by dragging them in:
///
/// ```ignore
/// rsx! {
///     <FileInput label="Upload documents" name="documents" accept=".pdf, .doc, .docx" multiple=true/>
/// }
/// ```
///
/// The files live in a native `<input type="file">` inside the dropzone, so
/// opening the file dialog (by pointer and by keyboard), the form submission
/// and the `required` validation are native. The children replace the default
/// content of the dropzone.
///
/// The list of the selected files, removing a file from it, adding files to a
/// `multiple` selection instead of replacing it, and drag-and-drop are done by
/// `wingy-hypertext-web` (`component::file_input`), wired up with
/// `init_file_inputs`/`listen_file_inputs`. The list items are cloned from the
/// `<template>` rendered here. The component carries the `blank` class while
/// no file is selected and `dragging` while files are dragged over the
/// dropzone.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = FILE_INPUT)]
#[props(builder)]
pub struct FileInput<'a> {
    /// Allows more than one file to be selected.
    pub multiple: bool,

    pub disabled: bool,

    pub required: bool,

    pub capture: Option<Capture>,

    #[prop(into)]
    pub name: Option<Cow<'a, str>>,

    /// A comma-separated list of the acceptable file types: extensions
    /// (`.pdf`), MIME types (`image/png`) or MIME wildcards (`image/*`).
    #[prop(into)]
    pub accept: Option<Cow<'a, str>>,

    /// The `id` of the form the control belongs to, when it is rendered
    /// outside of that form.
    #[prop(into)]
    pub form: Option<Cow<'a, str>>,

    #[prop(into)]
    pub label: Option<Cow<'a, str>>,

    #[prop(into)]
    pub hint: Option<Cow<'a, str>>,

    /// The built-in texts of the file input; the ones left unset are in English.
    pub texts: FileInputTexts<'a>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    /// Custom content of the dropzone.
    pub children: Option<&'a dyn Renderable>,
}

/// The built-in texts of a [`FileInput`]. `{}` stands for what a text is about.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FileInputTexts<'a> {
    /// The name of the button removing a file from the list; "Remove file".
    pub remove: Option<Cow<'a, str>>,
    /// Announced when a file is dropped in; "{} added", with its name.
    pub added: Option<Cow<'a, str>>,
    /// Announced when several are; "{} files added", with their number.
    pub added_many: Option<Cow<'a, str>>,
    /// Announced when a file is removed from the list; "{} removed", with its name.
    pub removed: Option<Cow<'a, str>>,
}

impl<'a> Renderable for FileInput<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let class_line = self.class_line_with(&[
            Self::CLASS,
            FORM_CONTROL,
            if self.required { REQUIRED } else { "" },
            if self.disabled { DISABLED } else { "" },
            if self.multiple { MULTIPLE } else { "" },
            BLANK,
        ]);
        let style_line = self.style_line_with(&[]);

        let capture = self.capture.map(|capture| capture.into_str());
        let multiple = self.multiple.then_some(true);
        let disabled = self.disabled.then_some(true);
        let required = self.required.then_some(true);

        rsx! {
            <div
                id=[id]
                class=[&class_line]
                style=[&style_line]
                data-text-added=[&self.texts.added]
                data-text-added-many=[&self.texts.added_many]
                data-text-removed=[&self.texts.removed]
                (self.get_attrs())
            >
                @if let Some(label) = &self.label {
                    <label class=LABEL>(label)</label>
                }
                <label class=FILE_INPUT_DROPZONE>
                    <input
                        class=CONTROL
                        type="file"
                        name=[&self.name]
                        accept=[&self.accept]
                        capture=[capture]
                        form=[&self.form]
                        aria-label=[&self.label]
                        multiple=[multiple]
                        disabled=[disabled]
                        required=[required]
                    />
                    @if let Some(children) = self.children {
                        (children)
                    } @else {
                        <span class=(FILE_INPUT_DROPZONE_ICON, " ", ICON)>(fontawesome_ext::regular::Upload)</span>
                        <span class=FILE_INPUT_DROPZONE_TEXT>
                            @if self.multiple {
                                "Drop files here or click to browse"
                            } @else {
                                "Drop a file here or click to browse"
                            }
                        </span>
                    }
                </label>
                // The list is empty until the client fills it from the template
                <div class=FILE_INPUT_LIST role="list"></div>
                <template>
                    <div class=FILE_INPUT_FILE role="listitem">
                        <span class=FILE_INPUT_FILE_THUMBNAIL>
                            <span class=(FILE_INPUT_FILE_ICON, " ", ICON)>(fontawesome::regular::File)</span>
                        </span>
                        <span class=FILE_INPUT_FILE_DETAILS>
                            <span class=FILE_INPUT_FILE_NAME></span>
                            <span class=FILE_INPUT_FILE_SIZE></span>
                        </span>
                        <button class=(FILE_INPUT_FILE_REMOVE, " ", UNSTYLED_BUTTON) type="button" aria-label=(self.texts.remove.as_deref().unwrap_or(text::default::REMOVE_FILE))>
                            (fontawesome::solid::Xmark)
                        </button>
                    </div>
                </template>
                @if let Some(hint) = &self.hint {
                    <small class=HINT>(hint)</small>
                }
            </div>
        }
        .render_to(buffer);
    }
}
