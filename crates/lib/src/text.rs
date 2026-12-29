//! The built-in texts of the components: the names of their buttons for
//! assistive devices. A component renders markup in the language of the
//! application, so every such text is a prop with an English default — a
//! `*_label` prop, or a labels struct where a component has several.
//!
//! What is said to a screen reader as things change is not a text of a
//! component: the components report what has happened with events, and the
//! application says it in its own words (`wingy_hypertext_web::util::announce`).

/// The English defaults.
pub mod default {
    pub const CLOSE: &str = "Close";
    pub const REMOVE: &str = "Remove";
    pub const REMOVE_FILE: &str = "Remove file";
    pub const CLEAR_ENTRY: &str = "Clear entry";
    pub const TAG_HELP: &str = "Press Backspace or Delete to remove this tag.";
    pub const OPEN_NAVIGATION: &str = "Open navigation";
    pub const TOGGLE_COLOR_SCHEME: &str = "Toggle color scheme";
    pub const TOGGLE_DIRECTION: &str = "Toggle text direction";
    pub const MINIMUM_VALUE: &str = "Minimum value";
    pub const MAXIMUM_VALUE: &str = "Maximum value";
}
