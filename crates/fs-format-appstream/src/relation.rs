//! Pattern: Value Object – `requires` / `recommends` / `supports` with the version and the comparison.

/// Which of the three relation blocks an item belongs to.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum RelationKind {
    /// `<requires>`.
    Requires,
    /// `<recommends>`.
    Recommends,
    /// `<supports>`.
    Supports,
}

/// The comparison of a `compare="..."` attribute.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum Compare {
    /// `eq`.
    Eq,
    /// `ne`.
    Ne,
    /// `lt`.
    Lt,
    /// `gt`.
    Gt,
    /// `le`.
    Le,
    /// `ge`.
    Ge,
    /// Any other value, kept as written.
    Other(String),
}

impl Compare {
    /// The comparison written as `compare="..."`; an unknown word becomes `Other`.
    #[must_use]
    pub fn from_text(written: &str) -> Self {
        match written {
            "eq" => Self::Eq,
            "ne" => Self::Ne,
            "lt" => Self::Lt,
            "gt" => Self::Gt,
            "le" => Self::Le,
            "ge" => Self::Ge,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// One entry of a relation block, for example `<id version="1.2" compare="ge">org.example.App</id>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct RelationItem {
    /// The element name (`id`, `modalias`, `kernel`, `memory`, ...), as written.
    pub item: String,
    /// The text of the element.
    pub value: String,
    /// The `version` attribute.
    pub version: Option<String>,
    /// The `compare` attribute; `None` when absent.
    pub compare: Option<Compare>,
}

impl RelationItem {
    /// An item without version and comparison.
    #[must_use]
    pub fn new(item: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            item: item.into(),
            value: value.into(),
            version: None,
            compare: None,
        }
    }
}

/// One relation block of a component.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Relation {
    /// Which block.
    pub kind: RelationKind,
    /// Its entries in file order.
    pub items: Vec<RelationItem>,
}

impl Relation {
    /// A block without entries.
    #[must_use]
    pub fn new(kind: RelationKind) -> Self {
        Self {
            kind,
            items: Vec::new(),
        }
    }
}
