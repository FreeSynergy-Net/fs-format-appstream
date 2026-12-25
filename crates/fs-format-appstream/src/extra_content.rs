//! Pattern: Value Object – the content-side parts of a component: content rating, translation completeness, the description as
//! blocks and the foreign part that keeps every element this crate has no name for.

/// The level of one content attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ContentLevel {
    /// `none`.
    None,
    /// `mild`.
    Mild,
    /// `moderate`.
    Moderate,
    /// `intense`.
    Intense,
    /// Any other word, as written.
    Other(String),
}

impl ContentLevel {
    /// The level from the element text.
    #[must_use]
    pub fn from_text(written: &str) -> Self {
        match written {
            "none" => Self::None,
            "mild" => Self::Mild,
            "moderate" => Self::Moderate,
            "intense" => Self::Intense,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// `<content_rating type="oars-1.1">` with its `<content_attribute id="...">level</content_attribute>` rows.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct ContentRating {
    /// The `type` of the rating scheme (for example `oars-1.1`); empty when absent.
    pub scheme: String,
    /// `(attribute id, level)` rows in file order.
    pub attributes: Vec<(String, ContentLevel)>,
}

impl ContentRating {
    /// An empty rating of this scheme.
    #[must_use]
    pub fn new(scheme: impl Into<String>) -> Self {
        Self {
            scheme: scheme.into(),
            attributes: Vec::new(),
        }
    }
}

/// `<lang percentage="95">de</lang>`: how complete a translation is.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Language {
    /// The language code.
    pub code: String,
    /// Percentage translated; `None` when not written or not a number.
    pub percentage: Option<u8>,
}

impl Language {
    /// A language without a percentage.
    #[must_use]
    pub fn new(code: impl Into<String>) -> Self {
        Self {
            code: code.into(),
            percentage: None,
        }
    }
}

/// One block of a description.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum DescriptionBlock {
    /// `<p>`: text with inline markup flattened.
    Paragraph(String),
    /// `<ol>`: the items, in order.
    Ordered(Vec<String>),
    /// `<ul>`: the items, in order.
    Unordered(Vec<String>),
}

/// A description as blocks, per language (`None` = without a language). The file order is kept; the markup form stays in
/// `Component::description`.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Described {
    /// `(language, blocks)` in file order.
    pub texts: Vec<(Option<String>, Vec<DescriptionBlock>)>,
}

impl Described {
    /// No description.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }

    /// The blocks written for exactly this language; no fallback.
    #[must_use]
    pub fn exact(&self, language: Option<&str>) -> Option<&[DescriptionBlock]> {
        self.texts
            .iter()
            .find(|(l, _)| l.as_deref() == language)
            .map(|(_, b)| b.as_slice())
    }
}

/// An element this crate has no name for, kept whole (name, attributes, text, children) so that nothing is dropped silently.
/// Examples: `<branding>`, `<kudos>`, `<mimetypes>`, `<agreement>`, `<suggests>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Foreign {
    /// The element name.
    pub name: String,
    /// Attributes as written (`xml:lang` as `lang`).
    pub attributes: Vec<(String, String)>,
    /// The own text, trimmed; empty when there is none.
    pub text: String,
    /// Child elements, kept to the depth the reader allows.
    pub children: Vec<Foreign>,
}

impl Foreign {
    /// An element with this name and nothing else.
    #[must_use]
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            attributes: Vec::new(),
            text: String::new(),
            children: Vec::new(),
        }
    }
}
