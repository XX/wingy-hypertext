//! The built-in texts of the components: the names of their buttons for
//! assistive devices, and what the client announces. A component renders
//! markup in the language of the application, so every such text is a prop
//! with an English default — a `*_label` prop, or a labels struct where a
//! component has several.
//!
//! The texts the client says — an announcement of a file removed from a list —
//! reach it through the markup: a text that is set is rendered as a `data-text-*`
//! attribute on the root of the component, and `wingy-hypertext-web` reads it
//! from there, falling back to the same English default. The names of these
//! attributes are the constants below. `{}` in a text stands for what the text
//! is about: the name of the file, the label of the option.

pub const COPIED: &str = "data-text-copied";
pub const ERROR: &str = "data-text-error";
pub const REMOVED: &str = "data-text-removed";
pub const CLEARED: &str = "data-text-cleared";
pub const ADDED: &str = "data-text-added";
pub const ADDED_MANY: &str = "data-text-added-many";
pub const SELECTED_ONE: &str = "data-text-selected-one";
pub const SELECTED_MANY: &str = "data-text-selected-many";

/// The English defaults, shared with the client.
pub mod default {
    pub const CLOSE: &str = "Close";
    pub const REMOVE: &str = "Remove";
    pub const REMOVE_FILE: &str = "Remove file";
    pub const CLEAR_ENTRY: &str = "Clear entry";
    pub const OPEN_NAVIGATION: &str = "Open navigation";
    pub const TOGGLE_COLOR_SCHEME: &str = "Toggle color scheme";
    pub const TOGGLE_DIRECTION: &str = "Toggle text direction";
    pub const MINIMUM_VALUE: &str = "Minimum value";
    pub const MAXIMUM_VALUE: &str = "Maximum value";

    pub const COPIED: &str = "Copied";
    pub const ERROR: &str = "Error";
    pub const REMOVED: &str = "{} removed";
    pub const CLEARED: &str = "Selection cleared";
    pub const ADDED: &str = "{} added";
    pub const ADDED_MANY: &str = "{} files added";
    pub const SELECTED_ONE: &str = "1 option selected";
    pub const SELECTED_MANY: &str = "{} options selected";
}
