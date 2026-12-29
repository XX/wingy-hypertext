//! The texts the client says, taken from the markup: a component renders the
//! ones the application has set as `data-text-*` attributes on its root (see
//! `wingy_hypertext::text`), and the English default stands in for the rest.

use std::borrow::Cow;

use web_sys::Element;

/// The text of `root` under the attribute `name`, or `default`.
pub fn text<'a>(root: &Element, name: &str, default: &'a str) -> Cow<'a, str> {
    root.get_attribute(name)
        .map(Into::into)
        .unwrap_or_else(|| Cow::Borrowed(default))
}

/// The same, with `{}` in the text replaced by `about`.
pub fn text_about(root: &Element, name: &str, default: &str, about: &str) -> String {
    fill(&text(root, name, default), about)
}

fn fill(template: &str, about: &str) -> String {
    template.replacen("{}", about, 1)
}

#[cfg(test)]
mod tests {
    use super::fill;

    #[test]
    fn placeholder_is_replaced_once() {
        assert_eq!(fill("{} removed", "report.pdf"), "report.pdf removed");
        assert_eq!(fill("Файл {} удалён", "a.txt"), "Файл a.txt удалён");
        // A text without a placeholder is said as it is
        assert_eq!(fill("Selection cleared", "x"), "Selection cleared");
        // What the text is about is not a template itself
        assert_eq!(fill("{} added", "{}.txt"), "{}.txt added");
    }
}
