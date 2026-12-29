use std::borrow::Cow;

use derive_more::{AsMut, AsRef};
use hypertext::prelude::{AriaAttributes, GlobalAttributes, hypertext_elements};
use hypertext::{Buffer, Renderable, rsx};
use iconic::fontawesome;
use wingy_hypertext_macros::{Props, const_str};

use crate::appearance::Appearance::Plain;
use crate::attributes::{CommonAttributeGetters, CommonAttributeSetters, CommonAttrs};
use crate::class::{
    DIALOG, DIALOG_BODY, DIALOG_CLOSE, DIALOG_FOOTER, DIALOG_HEADER, DIALOG_HEADER_ACTIONS, DIALOG_TITLE, ICON,
};
use crate::component::button::Button;
use crate::layout::INVISIBLE;
use crate::{attrs, div_component, text};

/// A dialog, appears above the page and requires the user's immediate
/// attention: confirmations, forms or focused tasks that interrupt the main
/// flow. Rendered as a `<dialog>` element and composed of [`DialogHeader`],
/// [`DialogBody`] and [`DialogFooter`]; the open/close behavior (modal display,
/// animations, `data-dialog` click handling, light dismiss, [Escape], body
/// scroll locking, `wg-show`/`wg-hide` events) is implemented in
/// `wingy-hypertext-web` (`layout::dialog`) and must be wired up on the client
/// with `init_dialogs`/`listen_dialogs`.
///
/// Any element with `data-dialog="open <id>"` opens the dialog with that id on
/// click, and elements with `data-dialog="close"` inside a dialog close it —
/// the header close button uses exactly this mechanism.
///
/// The dialog is named by its title. The title is rendered by another
/// component, so the two are tied by an id, given to both:
///
/// ```ignore
/// rsx! {
///     <Dialog id="settings" aria_labelledby="settings-title">
///         <DialogHeader title_id="settings-title">"Settings"</DialogHeader>
///         <DialogBody>"…"</DialogBody>
///     </Dialog>
/// }
/// ```
///
/// A dialog without a title is named with `aria_label`. A dialog that names
/// neither is named on the client: `init_dialogs` ties it to its title, giving
/// the title an id — which leaves the dialog unnamed until the client runs.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = DIALOG)]
#[props(builder)]
pub struct Dialog<'a> {
    /// Renders the dialog already open: `init_dialogs` shows it as a modal on the client.
    pub open: bool,

    /// When enabled, the dialog will be closed when the user clicks outside of it.
    pub light_dismiss: bool,

    /// The id of the element naming the dialog: its title, the `title_id` of
    /// [`DialogHeader`] or the `id` of [`DialogTitle`].
    #[prop(into)]
    pub aria_labelledby: Option<Cow<'a, str>>,

    /// The name of a dialog that shows no title. It is not displayed.
    #[prop(into)]
    pub aria_label: Option<Cow<'a, str>>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for Dialog<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let class_line = self.class_line_with(&[Self::CLASS]);
        let style_line = self.style_line_with(&[]);

        let open = self.open.then_some("");
        let light_dismiss = self.light_dismiss.then_some("");

        rsx! {
            <dialog
                id=[id]
                class=[&class_line]
                style=[&style_line]
                data-open=[open]
                data-light-dismiss=[light_dismiss]
                aria-labelledby=[&self.aria_labelledby]
                aria-label=[&self.aria_label]
                (self.get_attrs())
            >
                (self.children)
            </dialog>
        }
        .render_to(buffer);
    }
}

/// The dialog's header. By default its children are the dialog's title,
/// rendered next to the close button. You should always include a relevant
/// title, as it is required for proper accessibility.
///
/// With `bare` the children are rendered as is: compose the header from
/// [`DialogTitle`] and [`DialogHeaderActions`] to add actions next to the
/// close button.
///
/// `title_id` is the id of the title the header renders, for the
/// `aria_labelledby` of the dialog to refer to; in a `bare` header the id goes
/// to the [`DialogTitle`] itself.
///
/// Rendered as a `<div>`, not a `<header>`: `<dialog>` doesn't scope the banner
/// landmark away, so a `<header>` here would expose a second `banner` next to
/// the page's own.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = DIALOG_HEADER)]
#[props(builder)]
pub struct DialogHeader<'a> {
    pub bare: bool,

    /// The id of the title rendered by the header. Has no effect with `bare`.
    #[prop(into)]
    pub title_id: Cow<'a, str>,

    /// The name of the close button for assistive devices; "Close" by default.
    /// Has no effect with `bare`: there it is set on the header actions.
    #[prop(into)]
    pub close_label: Option<Cow<'a, str>>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for DialogHeader<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let class_line = self.class_line_with(&[Self::CLASS]);
        let style_line = self.style_line_with(&[]);

        let title_id: &str = &self.title_id;

        rsx! {
            <div id=[id] class=[&class_line] style=[&style_line] (self.get_attrs())>
                @if self.bare {
                    (self.children)
                } @else {
                    @if let Some(title) = &self.children {
                        <DialogTitle id=(title_id)>(title)</DialogTitle>
                    } @else {
                        <DialogTitle id=(title_id)/>
                    }
                    <DialogHeaderActions self_close_label=(self.close_label.clone())/>
                }
            </div>
        }
        .render_to(buffer);
    }
}

/// The dialog's title, labeling the dialog.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = DIALOG_TITLE)]
#[props(builder)]
pub struct DialogTitle<'a> {
    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for DialogTitle<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let class_line = self.class_line_with(&[Self::CLASS]);
        let style_line = self.style_line_with(&[]);

        rsx! {
            <h2 id=[id] class=[&class_line] style=[&style_line] (self.get_attrs())>
                @if let Some(title) = &self.children {
                    (title)
                } @else {
                    // An invisible character to prevent the header from collapsing
                    (INVISIBLE)
                }
            </h2>
        }
        .render_to(buffer);
    }
}

/// The actions in the dialog's header: the children followed by the close button.
#[derive(Default, AsRef, AsMut, Props)]
#[const_str(CLASS = DIALOG_HEADER_ACTIONS)]
#[props(builder)]
pub struct DialogHeaderActions<'a> {
    pub bare: bool,

    /// The name of the close button for assistive devices; "Close" by default.
    #[prop(into)]
    pub close_label: Option<Cow<'a, str>>,

    #[as_ref]
    #[as_mut]
    pub attributes: CommonAttrs<'a>,

    pub children: Option<&'a dyn Renderable>,
}

impl<'a> Renderable for DialogHeaderActions<'a> {
    fn render_to(&self, buffer: &mut Buffer) {
        let id = self.not_empty_id();
        let class_line = self.class_line_with(&[Self::CLASS]);
        let style_line = self.style_line_with(&[]);

        let close_label = self.close_label.as_deref().unwrap_or(text::default::CLOSE);

        rsx! {
            <div id=[id] class=[&class_line] style=[&style_line] (self.get_attrs())>
                (self.children)
                @if !self.bare {
                    <Button class=DIALOG_CLOSE appearance=Plain attrs=(attrs!["data-dialog" = &"close", "aria-label" = &close_label])>
                        <span class=ICON>
                            (fontawesome::solid::Xmark)
                        </span>
                    </Button>
                }
            </div>
        }
        .render_to(buffer);
    }
}

div_component!(DialogBody, DIALOG_BODY);

div_component!(
    /// The dialog's footer, usually one or more buttons representing various options.
    ///
    /// Rendered as a `<div>` for the same reason [`DialogHeader`] is: a `<footer>`
    /// inside a `<dialog>` would duplicate the page's `contentinfo` landmark.
    DialogFooter,
    DIALOG_FOOTER
);
