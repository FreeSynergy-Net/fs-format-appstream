//! Pattern: Value Object – texts in several languages and the multi-valued `<custom>` map.

use roxmltree::{Document, Node};

/// All text below `n`, tags dropped, white space squeezed to single blanks.
pub(crate) fn squeeze(n: Node) -> String {
    n.descendants()
        .filter(Node::is_text)
        .filter_map(|t| t.text())
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

/// The plain text of a markup string such as a `<description>` kept by [`Translated`] (`<p>One</p><p>Two</p>` gives `One Two`):
/// tags dropped, white space squeezed. A text that is not well formed is only squeezed, never refused.
#[must_use]
pub fn flat_text(markup: &str) -> String {
    match Document::parse(&format!("<d>{markup}</d>")) {
        Ok(doc) => squeeze(doc.root_element()),
        Err(_) => markup.split_whitespace().collect::<Vec<_>>().join(" "),
    }
}

/// A text that may come in several languages (`xml:lang`); the language `None` is the text without a language (`C`).
/// The order of the file is kept.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Translated {
    /// `(language, text)` pairs in file order; the text is as written (markup of a `<description>` is kept, not flattened).
    pub texts: Vec<(Option<String>, String)>,
}

impl Translated {
    /// An empty set of texts.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The text written for exactly this language (`None` = without a language); no fallback, choosing is the caller's job.
    #[must_use]
    pub fn exact(&self, language: Option<&str>) -> Option<&str> {
        self.texts
            .iter()
            .find(|(l, _)| l.as_deref() == language)
            .map(|(_, t)| t.as_str())
    }
}

/// The `<custom><value key="...">` pairs of a component. A key may appear several times (for example `fs:requires`);
/// nothing is merged, the order of the file is kept.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Custom {
    /// `(key, value)` pairs in file order; a value without text is the empty string.
    pub values: Vec<(String, String)>,
}

impl Custom {
    /// An empty map.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The first value of `key`.
    #[must_use]
    pub fn first(&self, key: &str) -> Option<&str> {
        self.values
            .iter()
            .find(|(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }

    /// Every value of `key`, in file order.
    pub fn all<'a>(&'a self, key: &'a str) -> impl Iterator<Item = &'a str> {
        self.values
            .iter()
            .filter(move |(k, _)| k == key)
            .map(|(_, v)| v.as_str())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn custom_keeps_repeated_keys_in_order() {
        let mut c = Custom::new();
        for v in ["a", "b"] {
            c.values.push(("fs:requires".into(), v.into()));
        }
        assert_eq!(c.all("fs:requires").collect::<Vec<_>>(), ["a", "b"]);
        assert_eq!(c.first("fs:requires"), Some("a"));
        assert_eq!(c.first("other"), None);
    }

    #[test]
    fn translated_exact_has_no_fallback() {
        let mut t = Translated::new();
        t.texts.push((None, "plain".into()));
        t.texts.push((Some("de".into()), "Text".into()));
        assert_eq!(t.exact(Some("de")), Some("Text"));
        assert_eq!(t.exact(None), Some("plain"));
        assert_eq!(t.exact(Some("fr")), None);
    }
}
