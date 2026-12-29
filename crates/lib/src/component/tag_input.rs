use std::borrow::Cow;

use derive_more::{AsMut, AsRef};
use hypertext::prelude::{AriaAttributes, GlobalAttributes, hypertext_elements};
use hypertext::{Buffer, Renderable, rsx};
use iconic::fontawesome;
use wingy_hypertext_macros::{Props, const_str};

use crate::appearance::Appearance;
use crate::attributes::{CommonAttributeGetters, CommonAttributeSetters, CommonAttrs};
use crate::class::{
    BLANK, CLEAR_BUTTON, CONTROL, DISABLED, END, FORM_CONTROL, HAS_TAGS, HINT, LABEL, PILL, READONLY, REQUIRED, START,
    TAG_INPUT, TAG_INPUT_BOX, TAG_INPUT_HELP, TAG_INPUT_VALIDITY, TAG_INPUT_VALUES, TAGS, UNSTYLED_BUTTON,
    VISUALLY_HIDDEN_FORCE,
};
use crate::component::tag::Tag;
use crate::{attrs, text};

/// The delimiter the `value` is split by when `delimiter` is empty.
const FALLBACK_DELIMITER: &str = ",";

/// Splits a delimiter-separated string into trimmed, non-empty tags. Each
/// character of `delimiter` is a delimiter of its own.
pub fn split_tags<'s>(value: &'s str, delimiter: &str) -> Vec<&'s str> {
    let delimiter = if delimiter.is_empty() {
        FALLBACK_DELIMITER
    } else {
        delimiter
    };

    value
        .split(|ch| delimiter.contains(ch))
        .map(str::trim)
        .filter(|tag| !tag.is_empty())
        .collect()
}

/// A field collecting a list of short values — keywords, addresses, labels —
/// as removable tags. A tag is added by typing and pressing [Enter] or a
/// delimiter, and each tag is submitted as a form value of its own under
/// `name`. Mirrors `wa-tag-input`.
///
/// ```ignore
/// rsx! {
///     <TagInput label="Skills" name="skills" value="Rust, CSS" placeholder="Add a skill"/>
/// }
/// ```
///
/// The initial tags are in the markup, with a hidden input for each, so the
/// value is there without the client. Adding and removing tags, the keyboard,
/// pasting and the validation of `required`, `min_tags` and `max_tags` are
/// done by `wingy-hypertext-web` (`component::tag_input`), wired up with
/// `init_tag_inputs`/`listen_tag_inputs`. The component carries the `blank`
/// class while it has no tags.
#[derive(AsRef, AsMut, Props)]
#[const_str(CLASS = TAG_INPUT)]
#[props(builder)]
pub struct TagInput<'a> {
    #[prop(impl_from)]
    pub appearance: Appearance,

    /// Draws a pill-style box, and pill-style tags.
    pub pill: bool,

    pub disabled: bool,

    /// The tags stay visible and are submitted, but can't be added or removed.
    pub readonly: bool,

    /// At least one tag must be added.
    pub required: bool,

    /// Allows the same tag to be added more than once.
    pub allow_duplicates: bool,

    /// Adds a clear button that removes all tags.
    pub with_clear: bool,

    /// No more tags can be added once there are this many.
    pub max_tags: Option<u32>,

    /// The least number of tags for the control to be valid, unless it has none.
    pub min_tags: Option<u32>,

    #[prop(into)]
    pub name: Option<Cow<'a, str>>,

    /// The initial tags, separated by the characters of `delimiter`.
    #[prop(into)]
    pub value: Option<Cow<'a, str>>,

    /// The characters that turn typed text into a tag, each a delimiter of its
    /// own: `",;"` takes both commas and semicolons. Pasted text is split by
    /// them too. With an empty string only [Enter] adds a tag, and the
    /// `value` is split by commas.
    #[prop(into)]
    pub delimiter: Cow<'a, str>,

    #[prop(into)]
    pub placeholder: Option<Cow<'a, str>>,

    #[prop(into)]
    pub label: Option<Cow<'a, str>>,

    #[prop(into)]
    pub hint: Option<Cow<'a, str>>,

    /// The name of the clear button for assistive devices; "Clear entry" by default.
    #[prop(into)]
    pub clear_label: Option<Cow<'a, str>>,

    /// The name of the remove button of a tag; "Remove" by default.
    #[prop(into)]
    pub remove_label: Option<Cow<'a, str>>,

    /// What a focused tag is described by for assistive devices; "Press
    /// Backspace or Delete to remove this tag." by default.
    #[prop(into)]
    pub tag_help: Option<Cow<'a, str>>,

    /// An element, such as an icon, at the start of the box.
    pub start: Option<&'a dyn Renderable>,

    /// An element at the end of the box.
    pub end: Option<&'a dyn Renderable>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,
}

impl<'a> Default for TagInput<'a> {
    fn default() -> Self {
        Self {
            appearance: Appearance::Outlined,
            pill: false,
            disabled: false,
            readonly: false,
            required: false,
            allow_duplicates: false,
            with_clear: false,
            max_tags: None,
            min_tags: None,
            name: None,
            value: None,
            delimiter: Cow::Borrowed(FALLBACK_DELIMITER),
            placeholder: None,
            label: None,
            hint: None,
            clear_label: None,
            remove_label: None,
            tag_help: None,
            start: None,
            end: None,
            attributes: CommonAttrs::default(),
        }
    }
}

impl<'a> Renderable for TagInput<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let tags = split_tags(self.value.as_deref().unwrap_or_default(), &self.delimiter);
        let at_max = self.max_tags.is_some_and(|max| tags.len() >= max as usize);

        let class_line = self.class_line_with(&[
            Self::CLASS,
            FORM_CONTROL,
            if self.pill { PILL } else { "" },
            if self.required { REQUIRED } else { "" },
            if self.disabled { DISABLED } else { "" },
            if self.readonly { READONLY } else { "" },
            if tags.is_empty() { BLANK } else { "" },
            self.appearance.into_str(),
        ]);
        let style_line = self.style_line_with(&[]);

        let disabled = self.disabled.then_some(true);
        let removable = !self.readonly;
        let remove_label = self.remove_label.as_deref().unwrap_or(text::default::REMOVE);
        // The placeholder is kept aside while no tag can be added
        let placeholder = self.placeholder.as_deref().filter(|_| !at_max);

        rsx! {
            <div
                id=[id]
                class=[&class_line]
                style=[&style_line]
                data-delimiter=(&*self.delimiter)
                data-max-tags=[self.max_tags]
                data-min-tags=[self.min_tags]
                data-allow-duplicates=[self.allow_duplicates.then_some("")]
                data-placeholder=[&self.placeholder]
                data-remove-label=[&self.remove_label]
                (self.get_attrs())
            >
                @if let Some(label) = &self.label {
                    <label class=LABEL>(label)</label>
                }
                <div class=(TAG_INPUT_BOX, if tags.is_empty() { "" } else { " " }, if tags.is_empty() { "" } else { HAS_TAGS })>
                    // What the browser validates: a hidden input is barred from
                    // validation, and the text box is while it is readonly. It comes
                    // first, so a custom error is always kept by it
                    <input
                        class=TAG_INPUT_VALIDITY
                        type="text"
                        tabindex="-1"
                        autocomplete="off"
                        aria-hidden="true"
                        value=[(!tags.is_empty()).then_some("1")]
                        disabled=[disabled]
                        required=[self.required.then_some(true)]
                    />
                    @if let Some(start) = self.start {
                        <span class=START>(start)</span>
                    }
                    @if removable {
                        <span class=(TAG_INPUT_HELP, " ", VISUALLY_HIDDEN_FORCE)>
                            (self.tag_help.as_deref().unwrap_or(text::default::TAG_HELP))
                        </span>
                    }
                    <div class=TAGS role="list">
                        @for tag in &tags {
                            <Tag
                                pill=(self.pill)
                                with_remove=(removable)
                                remove_label=(remove_label)
                                attrs=(attrs!["role" = &"listitem", "tabindex" = &"-1", "data-value" = tag])
                            >
                                (*tag)
                            </Tag>
                        }
                    </div>
                    <input
                        class=CONTROL
                        type="text"
                        placeholder=[placeholder]
                        disabled=[disabled]
                        readonly=[(self.readonly || at_max).then_some(true)]
                        autocomplete="off"
                    />
                    @if self.with_clear && removable {
                        <button
                            class=(CLEAR_BUTTON, " ", UNSTYLED_BUTTON)
                            type="button"
                            tabindex="-1"
                            aria-label=(self.clear_label.as_deref().unwrap_or(text::default::CLEAR_ENTRY))
                            hidden=[(tags.is_empty() || self.disabled).then_some(true)]
                        >
                            (fontawesome::regular::CircleXmark)
                        </button>
                    }
                    @if let Some(end) = self.end {
                        <span class=END>(end)</span>
                    }
                    // The submitted values: a hidden input per tag
                    <div class=TAG_INPUT_VALUES data-name=[&self.name] hidden>
                        @for tag in &tags {
                            <input type="hidden" name=[&self.name] value=(*tag) disabled=[disabled]/>
                        }
                    </div>
                </div>
                @if let Some(hint) = &self.hint {
                    <small class=HINT>(hint)</small>
                }
            </div>
        }
        .render_to(buffer);
    }
}
