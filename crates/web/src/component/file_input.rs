//! A `FileInput` behavior: the list of the selected files, removing a file
//! from it, adding files to a `multiple` selection instead of replacing it, and
//! dropping files (and folders) onto the dropzone.
//!
//! The files are held by the native `<input type="file">`, so the dialog, the
//! form submission and the validation stay native. The component keeps its own
//! copy of the selection next to it — a native control forgets the previous
//! files on every pick — and writes the result back to the control, so the two
//! always agree. Use [`files`] and [`set_files`] to work with the selection.

use std::collections::VecDeque;
use std::iter;

use const_format::concatcp;
use js_sys::{Array, Promise, Reflect};
use wasm_bindgen::{JsCast, JsValue};
use wasm_bindgen_futures::{JsFuture, spawn_local};
use wasm_dom as dom;
use wasm_dom::event::EventListener;
use wasm_dom::existing::access::CastToElement;
use web_sys::{
    AddEventListenerOptions, DataTransfer, DragEvent, Element, Event, File, FileSystemDirectoryEntry, FileSystemEntry,
    FileSystemFileEntry, HtmlFormElement, HtmlInputElement, HtmlTemplateElement, Node, Url,
};
use wingy_hypertext::class::{
    BLANK, CONTROL, DRAGGING, FILE_INPUT, FILE_INPUT_DROPZONE, FILE_INPUT_FILE, FILE_INPUT_FILE_IMAGE,
    FILE_INPUT_FILE_NAME, FILE_INPUT_FILE_REMOVE, FILE_INPUT_FILE_SIZE, FILE_INPUT_FILE_THUMBNAIL, FILE_INPUT_LIST,
};
use wingy_hypertext::convert::format_bytes;

use crate::util::announce::announce;
use crate::util::event;

const FILE_INPUT_SELECTOR: &str = concatcp!('.', FILE_INPUT);

pub struct FileInputHandle<T = HtmlInputElement> {
    pub element: Element,
    pub control: T,
}

impl<T> FileInputHandle<T> {
    /// The selection of a file input: a property on the element object holding an
    /// array of `File`s. It is a property rather than markup because files can't
    /// be expressed in markup, and because a file input restored from the htmx
    /// history cache has to come back without it — and so without stale files.
    pub const FILES: &str = "wgFiles";

    /// The object URLs of the image thumbnails currently in the list, revoked when
    /// the list is rendered again.
    pub const THUMBNAIL_URLS: &str = "wgFileThumbnailUrls";

    /// Set while the component reports a change of its own, so the events it
    /// dispatches are not taken for a pick made in the file dialog.
    pub const NOTIFYING: &str = "wgFilesNotifying";

    pub fn stored_files(&self) -> Option<Vec<File>> {
        let files = Reflect::get(&self.element, &Self::FILES.into())
            .ok()?
            .dyn_into::<Array>()
            .ok()?;
        Some(files.iter().filter_map(|file| file.dyn_into().ok()).collect())
    }
}

impl FileInputHandle<()> {
    pub fn from_element(element: Element) -> Self {
        Self { element, control: () }
    }

    pub fn control_of(&self) -> Option<HtmlInputElement> {
        self.element
            .query_selector(concatcp!('.', CONTROL, "[type=file]"))
            .ok()??
            .dyn_into()
            .ok()
    }

    pub fn into_with_control(self) -> Option<FileInputHandle<HtmlInputElement>> {
        let control = self.control_of()?;

        Some(FileInputHandle {
            element: self.element,
            control,
        })
    }
}

impl FileInputHandle<HtmlInputElement> {
    pub fn from_element_with_control(element: Element) -> Option<Self> {
        FileInputHandle::from_element(element).into_with_control()
    }

    pub fn from_control_event(event: &Event) -> Option<Self> {
        let control = event.target()?.dyn_into::<HtmlInputElement>().ok()?;
        let element = control.closest(FILE_INPUT_SELECTOR).ok()??;

        Some(Self { element, control })
    }

    fn control_files(&self) -> Vec<File> {
        self.control
            .files()
            .map(|list| (0..list.length()).filter_map(|index| list.get(index)).collect())
            .unwrap_or_default()
    }

    /// Makes `files` the selection: stores them, writes them to the native control
    /// and renders the list. Doesn't dispatch anything.
    fn apply(&self, files: &[File]) -> Option<()> {
        let files = if self.control.multiple() {
            files
        } else {
            &files[..files.len().min(1)]
        };

        // A `FileList` can't be built directly; a `DataTransfer` is the way to get one
        let transfer = DataTransfer::new().ok()?;
        for file in files {
            transfer.items().add_with_file(file).ok();
        }
        self.control.set_files(transfer.files().as_ref());

        Reflect::set(&self.element, &Self::FILES.into(), &files.iter().collect::<Array>()).ok();
        self.element
            .class_list()
            .toggle_with_force(BLANK, files.is_empty())
            .ok();

        self.render_list(files)
    }

    fn notify(&self) {
        Reflect::set(&self.element, &Self::NOTIFYING.into(), &JsValue::TRUE).ok();
        event::dispatch(&self.control, event::INPUT, true).ok();
        event::dispatch(&self.control, event::CHANGE, true).ok();
        Reflect::set(&self.element, &Self::NOTIFYING.into(), &JsValue::FALSE).ok();
    }

    fn render_list(&self, files: &[File]) -> Option<()> {
        let list = self
            .element
            .query_selector(concatcp!(":scope > .", FILE_INPUT_LIST))
            .ok()??;
        let template = self
            .element
            .query_selector(":scope > template")
            .ok()??
            .dyn_into::<HtmlTemplateElement>()
            .ok()?;
        let prototype = template.content().first_element_child()?;

        if let Ok(urls) = Reflect::get(&self.element, &Self::THUMBNAIL_URLS.into())
            && let Ok(urls) = urls.dyn_into::<Array>()
        {
            for url in urls.iter().filter_map(|url| url.as_string()) {
                Url::revoke_object_url(&url).ok();
            }
        }

        let urls = Array::new();
        list.set_inner_html("");
        for file in files {
            let item = prototype.clone_node_with_deep(true).ok()?.dyn_into::<Element>().ok()?;

            if let Some(name) = item.query_selector(concatcp!('.', FILE_INPUT_FILE_NAME)).ok()? {
                name.set_text_content(Some(&file.name()));
                name.set_attribute("title", &file.name()).ok();
            }
            if let Some(size) = item.query_selector(concatcp!('.', FILE_INPUT_FILE_SIZE)).ok()? {
                size.set_text_content(Some(&format_bytes(file.size() as u64)));
            }
            if file.type_().starts_with("image/")
                && let Some(thumbnail) = item.query_selector(concatcp!('.', FILE_INPUT_FILE_THUMBNAIL)).ok()?
                && let Ok(url) = Url::create_object_url_with_blob(file)
                && let Ok(image) = dom::existing::document().create_element("img")
            {
                image.set_class_name(FILE_INPUT_FILE_IMAGE);
                image.set_attribute("alt", "").ok();
                image.set_attribute("src", &url).ok();
                urls.push(&url.into());

                thumbnail.set_inner_html("");
                thumbnail.append_child(&image).ok();
            }

            list.append_child(&item).ok()?;
        }
        Reflect::set(&self.element, &Self::THUMBNAIL_URLS.into(), &urls).ok();

        Some(())
    }

    fn add_dropped(&self, dropped: Vec<File>) -> Option<()> {
        let accept = self.control.accept();
        let dropped: Vec<File> = dropped
            .into_iter()
            .filter(|file| accepts(&accept, &file.name(), &file.type_()))
            .collect();

        if dropped.is_empty() {
            return None;
        }

        let added = added_message(&dropped);
        let files = if self.control.multiple() {
            merge(self.files(), dropped)
        } else {
            dropped
        };

        self.set_files(&files)?;
        // A drop is seen in the list only; the dialog of a pick is the
        // browser's own, and tells of its files itself
        announce(&added);

        Some(())
    }

    /// The selected files, in the order they are listed.
    pub fn files(&self) -> Vec<File> {
        self.stored_files().unwrap_or_else(|| self.control_files())
    }

    /// Replaces the selection and reports it with bubbling `input` and `change`
    /// events on the control, as a pick in the file dialog would. A file input
    /// without `multiple` keeps the first file only.
    pub fn set_files(&self, files: &[File]) -> Option<()> {
        self.apply(files)?;
        self.notify();

        Some(())
    }

    /// Takes over a pick made in the file dialog: the native control now holds
    /// only the picked files, so a `multiple` selection gets them added to the
    /// files it had.
    pub fn pick(&self, event: &Event) -> Option<()> {
        let notifying =
            Reflect::get(&self.element, &Self::NOTIFYING.into()).is_ok_and(|notifying| notifying.is_truthy());
        if self.control.type_() != "file" || notifying {
            return None;
        }

        let picked = self.control_files();
        let current = self.stored_files().unwrap_or_default();

        // Some browsers empty the control when the dialog is canceled. The
        // selection is removed file by file here, so that is not a change
        if picked.is_empty() {
            if !current.is_empty() {
                self.apply(&current);
                event.stop_propagation();
            }
            return Some(());
        }

        let files = if self.control.multiple() {
            merge(current, picked)
        } else {
            picked
        };
        self.apply(&files)
    }

    pub fn remove(&self, item: &Element) -> Option<()> {
        if self.control.disabled() {
            return None;
        }

        let index = iter::successors(item.previous_element_sibling(), Element::previous_element_sibling).count();
        let mut files = self.files();
        if index >= files.len() {
            return None;
        }

        let removed = files.remove(index);
        self.set_files(&files)?;
        announce(&removed_message(&removed));

        // The button is gone with its item; keep the focus in the component
        self.control.focus().ok()
    }
}

// What a screen reader is told of a change of the list, which is for the eye
// only.
fn added_message(files: &[File]) -> String {
    match files {
        [file] => format!("{} added", file.name()),
        files => format!("{} files added", files.len()),
    }
}

fn removed_message(file: &File) -> String {
    format!("{} removed", file.name())
}

/// Whether a file matches the `accept` attribute of a control: a
/// comma-separated list of extensions (`.pdf`), MIME types (`image/png`) and
/// MIME wildcards (`image/*`). The file dialog applies it on its own; dropped
/// files have to be checked by hand.
pub fn accepts(accept: &str, name: &str, mime: &str) -> bool {
    let mut specifiers = accept
        .split(',')
        .map(|specifier| specifier.trim().to_lowercase())
        .filter(|specifier| !specifier.is_empty())
        .peekable();
    if specifiers.peek().is_none() {
        return true;
    }

    let name = name.to_lowercase();
    let mime = mime.to_lowercase();

    specifiers.any(|specifier| {
        if specifier.starts_with('.') {
            name.ends_with(&specifier)
        } else if let Some(kind) = specifier.strip_suffix("/*") {
            mime.split_once('/').is_some_and(|(mime_kind, _)| mime_kind == kind)
        } else {
            mime == specifier
        }
    })
}

fn is_same_file(left: &File, right: &File) -> bool {
    left.name() == right.name() && left.size() == right.size() && left.last_modified() == right.last_modified()
}

/// Adds the files to the selection, skipping the ones already in it — picking
/// or dropping the same file twice doesn't list it twice.
fn merge(mut files: Vec<File>, added: Vec<File>) -> Vec<File> {
    for file in added {
        if !files.iter().any(|existing| is_same_file(existing, &file)) {
            files.push(file);
        }
    }
    files
}

pub struct FileInputDragHandle {
    pub handle: FileInputHandle<HtmlInputElement>,
    pub dropzone: Element,
    pub transfer: DataTransfer,
}

impl FileInputDragHandle {
    /// The file input and the dropzone a drag event is over, unless the file
    /// input is disabled or the drag carries no files.
    pub fn from_drag_event(event: &Event) -> Option<Self> {
        let target = event.target()?.maybe_into_element()?;
        let dropzone = target.closest(concatcp!('.', FILE_INPUT_DROPZONE)).ok()??;
        let file_input = dropzone.closest(FILE_INPUT_SELECTOR).ok()??;
        let handle = FileInputHandle::from_element_with_control(file_input)?;

        if handle.control.disabled() {
            return None;
        }

        let transfer = event.dyn_ref::<DragEvent>()?.data_transfer()?;
        if !transfer.types().includes(&"Files".into(), 0) {
            return None;
        }

        Some(Self {
            handle,
            dropzone,
            transfer,
        })
    }

    pub fn drag_over(&self, event: &Event) -> Option<()> {
        // Without this the browser doesn't consider the dropzone a drop target
        event.prevent_default();
        self.transfer.set_drop_effect("copy");
        self.handle.element.class_list().add_1(DRAGGING).ok()
    }

    pub fn drag_leave(&self, event: &Event) -> Option<()> {
        // Moving between the children of the dropzone is not leaving it
        let entered = event
            .dyn_ref::<DragEvent>()?
            .related_target()
            .and_then(|related| related.dyn_into::<Node>().ok());

        if entered.is_some_and(|entered| self.dropzone.contains(Some(&entered))) {
            return None;
        }

        self.handle.element.class_list().remove_1(DRAGGING).ok()
    }

    pub fn drop(self, event: &Event) -> Option<()> {
        event.prevent_default();
        self.handle.element.class_list().remove_1(DRAGGING).ok();

        // The items are only readable while the event is being dispatched, so the
        // files and the folder entries are taken out of them right away
        let mut dropped = Vec::new();
        let mut directories = Vec::new();
        let items = self.transfer.items();
        for item in (0..items.length()).filter_map(|index| items.get(index)) {
            if item.kind() != "file" {
                continue;
            }
            match item.webkit_get_as_entry().ok().flatten() {
                Some(entry) if entry.is_directory() => directories.push(entry),
                _ => dropped.extend(item.get_as_file().ok().flatten()),
            }
        }
        if dropped.is_empty()
            && directories.is_empty()
            && let Some(list) = self.transfer.files()
        {
            dropped.extend((0..list.length()).filter_map(|index| list.get(index)));
        }

        if directories.is_empty() {
            return self.handle.add_dropped(dropped);
        }

        // Reading a folder is asynchronous
        spawn_local(async move {
            dropped.extend(read_directories(directories).await);
            self.handle.add_dropped(dropped);
        });

        Some(())
    }
}

/// Collects the files of the dropped folders, with the folders nested in them.
async fn read_directories(directories: Vec<FileSystemEntry>) -> Vec<File> {
    let mut pending = VecDeque::from(directories);
    let mut files = Vec::new();

    while let Some(entry) = pending.pop_front() {
        if entry.is_file() {
            let entry = entry.unchecked_into::<FileSystemFileEntry>();
            let file = Promise::new(&mut |resolve, reject| {
                entry.file_with_callback_and_callback(&resolve, &reject);
            });
            if let Ok(file) = JsFuture::from(file).await
                && let Ok(file) = file.dyn_into()
            {
                files.push(file);
            }
        } else if entry.is_directory() {
            let reader = entry.unchecked_into::<FileSystemDirectoryEntry>().create_reader();

            // A reader hands the entries out in batches, until an empty one
            loop {
                let batch = Promise::new(&mut |resolve, reject| {
                    reader.read_entries_with_callback_and_callback(&resolve, &reject).ok();
                });
                let Ok(batch) = JsFuture::from(batch).await else {
                    break;
                };
                let batch = batch.unchecked_into::<Array>();
                if batch.length() == 0 {
                    break;
                }
                pending.extend(batch.iter().map(JsValue::unchecked_into::<FileSystemEntry>));
            }
        }
    }

    files
}

/// Brings every file input on the page in line with its control. Run it after
/// every render: a swap brings new markup, and a file input restored from the
/// history cache comes back with a list of files it no longer holds.
pub fn init_file_inputs() {
    for file_input in dom::existing::select_all_elements(FILE_INPUT_SELECTOR) {
        let handle = FileInputHandle::from_element(file_input);
        if handle.stored_files().is_none()
            && let Some(handle) = handle.into_with_control()
        {
            handle.apply(&handle.control_files());
        }
    }
}

/// Installs the document-level listeners of the file inputs.
pub fn listen_file_inputs() {
    let document = dom::existing::document();

    // In the capture phase, so the selection is settled before any other
    // listener of these events reads it
    let capture = AddEventListenerOptions::new();
    capture.set_capture(true);
    for event_type in [event::INPUT, event::CHANGE] {
        document.add_steady_event_listener_with_options(
            event_type,
            |event| {
                handle_pick(&event);
            },
            &capture,
        );
    }

    document.add_steady_event_listener("click", |event| {
        handle_remove(&event);
    });
    document.add_steady_event_listener("reset", |event| {
        handle_reset(&event);
    });
    for event_type in ["dragenter", "dragover"] {
        document.add_steady_event_listener(event_type, |event| {
            handle_drag_over(&event);
        });
    }
    document.add_steady_event_listener("dragleave", |event| {
        handle_drag_leave(&event);
    });
    document.add_steady_event_listener("drop", |event| {
        handle_drop(&event);
    });
}

pub fn handle_pick(event: &Event) -> Option<()> {
    let handle = FileInputHandle::from_control_event(event)?;
    handle.pick(event)
}

pub fn handle_remove(event: &Event) -> Option<()> {
    let target = event.target()?.maybe_into_element()?;
    let button = target.closest(concatcp!('.', FILE_INPUT_FILE_REMOVE)).ok()??;
    let item = button.closest(concatcp!('.', FILE_INPUT_FILE)).ok()??;
    let file_input = item.closest(FILE_INPUT_SELECTOR).ok()??;

    FileInputHandle::from_element(file_input)
        .into_with_control()?
        .remove(&item)
}

/// A form reset empties the native control. It happens after the event is
/// dispatched (and not at all if a listener cancels it), so the file inputs of
/// the form follow their controls a moment later.
pub fn handle_reset(event: &Event) -> Option<()> {
    let form = event.target()?.dyn_into::<HtmlFormElement>().ok()?;

    dom::set_timeout(
        move || {
            for file_input in dom::existing::select_all_elements(FILE_INPUT_SELECTOR) {
                let handle = FileInputHandle::from_element(file_input);
                if let Some(handle) = handle.into_with_control()
                    && handle.control.form().as_ref() == Some(&form)
                {
                    handle.apply(&handle.control_files());
                }
            }
        },
        0,
    )
    .ok()
    .map(drop)
}

pub fn handle_drag_over(event: &Event) -> Option<()> {
    FileInputDragHandle::from_drag_event(event)?.drag_over(event)
}

pub fn handle_drag_leave(event: &Event) -> Option<()> {
    FileInputDragHandle::from_drag_event(event)?.drag_leave(event)
}

pub fn handle_drop(event: &Event) -> Option<()> {
    FileInputDragHandle::from_drag_event(event)?.drop(event)
}

#[cfg(test)]
mod tests {
    use super::accepts;

    #[test]
    fn accept_specifiers() {
        // No restriction
        assert!(accepts("", "notes.txt", "text/plain"));
        assert!(accepts(" , ", "notes.txt", "text/plain"));

        // Extensions, whatever the case
        assert!(accepts(".pdf, .doc, .docx", "Report.PDF", "application/pdf"));
        assert!(!accepts(".pdf, .doc, .docx", "report.txt", "text/plain"));
        assert!(!accepts(".pdf", "pdf", ""));

        // MIME types and wildcards
        assert!(accepts("image/jpeg, image/png", "photo.png", "image/png"));
        assert!(!accepts("image/jpeg, image/png", "photo.gif", "image/gif"));
        assert!(accepts("image/*", "photo.gif", "image/gif"));
        assert!(!accepts("image/*", "clip.mp4", "video/mp4"));
        assert!(!accepts("image/*", "unknown", ""));

        // Mixed
        assert!(accepts("image/*,.pdf", "report.pdf", "application/pdf"));
    }
}
