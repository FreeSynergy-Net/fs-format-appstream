//! Pattern: Result Object – what could not be read, never silently dropped.

use std::fmt;

/// The text is not usable at all (not XML, or not a `<components>` / `<component>` document).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ReadError {
    /// What is wrong, in plain words.
    pub message: String,
}

impl ReadError {
    /// An error with this message.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            message: message.into(),
        }
    }
}

impl fmt::Display for ReadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for ReadError {}

/// One component of a collection that could not be read; the others are still returned.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct ComponentError {
    /// Zero-based position of the `<component>` in the collection.
    pub index: usize,
    /// Its `<id>` when that could be read.
    pub id: Option<String>,
    /// What is wrong, in plain words.
    pub message: String,
}

impl ComponentError {
    /// An error for the component at `index`.
    #[must_use]
    pub fn new(index: usize, id: Option<String>, message: impl Into<String>) -> Self {
        Self {
            index,
            id,
            message: message.into(),
        }
    }
}
