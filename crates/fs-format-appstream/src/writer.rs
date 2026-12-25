//! Pattern: Builder – writes the typed data of this crate back as `AppStream` XML: a [`Collection`] as `<components>`, a single
//! [`Component`] as a metainfo file. The writer stands beside the reader, it is not a part of it.
//!
//! Byte-stable: the same data always gives the same bytes. The elements come in one fixed order, the attributes too (the named
//! ones first, then the other ones in the order held), lists keep their order; the layout is fixed (XML declaration, two blanks per
//! level, `\n` line breaks, a closing `\n`); the escaping rule is the one in `writer_escape`.
//!
//! Nothing is dropped silently: what cannot be written is listed in the docs of [`write_component`].

use std::fmt;

use crate::writer_check::{check_component, check_root};
use crate::writer_out::{Out, Tag};
use crate::{Collection, Component, writer_component};

#[cfg(doc)]
use crate::ReadLimits;

/// Why the data could not be written; nothing was written.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct WriteError {
    /// The `<id>` of the component that could not be written; `None` for the collection itself.
    pub component: Option<String>,
    /// What is wrong, in plain words.
    pub message: String,
}

impl WriteError {
    /// An error with this message, not tied to a component.
    #[must_use]
    pub fn new(message: impl Into<String>) -> Self {
        Self {
            component: None,
            message: message.into(),
        }
    }

    /// The same error, tied to the component with this id.
    #[must_use]
    pub fn in_component(mut self, id: &str) -> Self {
        self.component = Some(id.to_owned());
        self
    }
}

impl fmt::Display for WriteError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match &self.component {
            Some(id) => write!(f, "component `{id}`: {}", self.message),
            None => f.write_str(&self.message),
        }
    }
}

impl std::error::Error for WriteError {}

/// Writes a collection as an `AppStream` collection file (`<components>`), byte-stable.
///
/// # Errors
/// [`WriteError`] when the collection holds `errors` or any part cannot be written so that it reads back the same (see
/// [`write_component`]); nothing is returned then.
pub fn write_collection(collection: &Collection) -> Result<String, WriteError> {
    if !collection.errors.is_empty() {
        return Err(WriteError::new(format!(
            "the collection holds {} components that could not be read (`errors`); they have no data to write, remove them first",
            collection.errors.len()
        )));
    }
    let serial = collection.fs_serial.map(|number| number.to_string());
    let expires = collection.fs_expires.map(|number| number.to_string());
    let root = Tag::new("components")
        .optional("version", collection.version.as_deref())
        .optional("origin", collection.origin.as_deref())
        .optional("fs-serial", serial.as_deref())
        .optional("fs-expires", expires.as_deref())
        .others(&collection.other_attributes);
    check_root(&root_only(&root)?, collection)?;
    let mut out = Out::new();
    out.declaration()?;
    if collection.components.is_empty() {
        out.empty(&root)?;
        return out.finish();
    }
    out.start(&root)?;
    for component in &collection.components {
        // The same events as the single file, so what was checked there is what lands here (only the indentation differs).
        write_component(component)?;
        writer_component::component(&mut out, component)
            .map_err(|error| error.in_component(&component.id))?;
    }
    out.end("components")?;
    out.finish()
}

/// Writes one component as an `AppStream` metainfo file (root `<component>`), byte-stable.
///
/// Escaping: in text `&`, `<`, `>` and a carriage return are written as references; in attribute values (double quotes) also
/// `"`, tab and line feed; `'` stays as it is. Description markup is XML already and is written as held.
///
/// Nothing is dropped silently. After a component (and the root of a collection) is written, the text is read back with the
/// bounded reader of this crate ([`ReadLimits::untrusted`]) and compared with the data; when anything differs, the write is
/// REFUSED with the field named, so `read(write(x)) == x` holds for every component that is written. Only `Component::warnings`
/// is left out of that comparison: it describes a reading, it is not data of the file. What cannot be written:
/// 1. `Collection::errors` (components that could not be read have no data): a collection with errors is refused.
/// 2. A value the reader would read differently: a text with blanks at its ends or doubled inside where the reader trims or
///    squeezes, an empty text where the reader reads "absent", `media_types` that are not the media types of `provides`,
///    `description_blocks` that do not follow from `description`, a size whose `bytes` do not follow from its text, an `Other`
///    word that is a known word, relation blocks out of the order the reader groups them in, a foreign part with a name the reader
///    files elsewhere or nested deeper than [`ReadLimits::DEFAULT_FOREIGN_DEPTH`].
/// 3. A character XML 1.0 cannot carry, a name XML does not allow, an attribute held twice, description markup that is not one
///    well-formed fragment.
///
/// # Errors
/// [`WriteError`] when any part cannot be written so that it reads back the same (the list above).
pub fn write_component(component: &Component) -> Result<String, WriteError> {
    let written = single_file(component).map_err(|error| error.in_component(&component.id))?;
    check_component(&written, component).map_err(|error| error.in_component(&component.id))?;
    Ok(written)
}

fn single_file(component: &Component) -> Result<String, WriteError> {
    let mut out = Out::new();
    out.declaration()?;
    writer_component::component(&mut out, component)?;
    out.finish()
}

/// The root alone, for the check of its attributes.
fn root_only(root: &Tag<'_>) -> Result<String, WriteError> {
    let mut out = Out::new();
    out.empty(root)?;
    out.finish()
}
