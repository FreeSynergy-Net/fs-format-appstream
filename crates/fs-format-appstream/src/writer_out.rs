//! Pattern: Builder – the one place where XML text is produced: element tags with their attributes in a fixed order and the
//! layout (declaration, two blanks per level, `\n` line breaks, a closing `\n`). Built on `quick-xml`,
//! which only the writer modules use.
//!
//! The escaping rule and the name check are in `writer_escape`.

use std::borrow::Cow;

use quick_xml::Writer;
use quick_xml::events::attributes::Attribute;
use quick_xml::events::{BytesDecl, BytesEnd, BytesStart, BytesText, Event};
use quick_xml::name::QName;

use crate::writer::WriteError;
use crate::writer_escape::{
    check_attribute_name, check_element_name, check_markup, escape_attribute, escape_text,
};

/// One element tag: its name and its attributes in the order they are written.
pub(crate) struct Tag<'a> {
    name: &'a str,
    attributes: Vec<(&'a str, Cow<'a, str>)>,
}

impl<'a> Tag<'a> {
    /// A tag without attributes.
    pub(crate) fn new(name: &'a str) -> Self {
        Self {
            name,
            attributes: Vec::new(),
        }
    }

    /// Adds an attribute.
    pub(crate) fn attribute(mut self, key: &'a str, value: &'a str) -> Self {
        self.attributes.push((key, Cow::Borrowed(value)));
        self
    }

    /// Adds an attribute when there is a value.
    pub(crate) fn optional(self, key: &'a str, value: Option<&'a str>) -> Self {
        match value {
            Some(value) => self.attribute(key, value),
            None => self,
        }
    }

    /// Adds a number attribute when there is a value.
    pub(crate) fn number(mut self, key: &'a str, value: Option<impl ToString>) -> Self {
        if let Some(value) = value {
            self.attributes.push((key, Cow::Owned(value.to_string())));
        }
        self
    }

    /// Adds every pair, in the order held.
    pub(crate) fn others(mut self, pairs: &'a [(String, String)]) -> Self {
        for (key, value) in pairs {
            self.attributes.push((key, Cow::Borrowed(value)));
        }
        self
    }

    /// The tag for `quick-xml`, after the name check, the escaping and the check for a repeated attribute.
    fn build(&self) -> Result<BytesStart<'a>, WriteError> {
        check_element_name(self.name)?;
        let mut start = BytesStart::new(self.name);
        for (position, (key, value)) in self.attributes.iter().enumerate() {
            check_attribute_name(key)?;
            if self
                .attributes
                .iter()
                .take(position)
                .any(|(seen, _)| seen == key)
            {
                return Err(WriteError::new(format!(
                    "<{}> would carry the attribute `{key}` twice",
                    self.name
                )));
            }
            start.push_attribute(Attribute {
                key: QName(key),
                value: Cow::Owned(escape_attribute(value)?),
            });
        }
        Ok(start)
    }
}

/// The text being written, with the layout of this crate.
pub(crate) struct Out {
    writer: Writer<Vec<u8>>,
}

impl Out {
    /// An empty text with two blanks per level.
    pub(crate) fn new() -> Self {
        Self {
            writer: Writer::new_with_indent(Vec::new(), ' ', 2),
        }
    }

    fn event(&mut self, event: Event<'_>) -> Result<(), WriteError> {
        self.writer
            .write_event(event)
            .map_err(|error| WriteError::new(format!("the XML text could not be written: {error}")))
    }

    /// `<?xml version="1.0" encoding="UTF-8"?>`.
    pub(crate) fn declaration(&mut self) -> Result<(), WriteError> {
        self.event(Event::Decl(BytesDecl::new("1.0", Some("UTF-8"), None)))
    }

    /// An opening tag.
    pub(crate) fn start(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let start = tag.build()?;
        self.event(Event::Start(start))
    }

    /// A closing tag.
    pub(crate) fn end(&mut self, name: &str) -> Result<(), WriteError> {
        self.event(Event::End(BytesEnd::new(name)))
    }

    /// An element without content: `<name .../>`.
    pub(crate) fn empty(&mut self, tag: &Tag<'_>) -> Result<(), WriteError> {
        let start = tag.build()?;
        self.event(Event::Empty(start))
    }

    /// An element holding only text (escaped); an empty text gives `<name .../>`.
    pub(crate) fn text(&mut self, tag: &Tag<'_>, text: &str) -> Result<(), WriteError> {
        self.content(tag, Cow::Owned(escape_text(text)?))
    }

    /// An element holding markup that is XML already (a description); checked to be one well-formed fragment, written as held.
    pub(crate) fn markup(&mut self, tag: &Tag<'_>, markup: &str) -> Result<(), WriteError> {
        check_markup(tag.name, markup)?;
        self.content(tag, Cow::Borrowed(markup))
    }

    /// Bare text (escaped) inside the element opened last, before its children.
    pub(crate) fn text_only(&mut self, text: &str) -> Result<(), WriteError> {
        let escaped = escape_text(text)?;
        self.event(Event::Text(BytesText::from_escaped(escaped)))
    }

    fn content(&mut self, tag: &Tag<'_>, escaped: Cow<'_, str>) -> Result<(), WriteError> {
        if escaped.is_empty() {
            return self.empty(tag);
        }
        self.start(tag)?;
        self.event(Event::Text(BytesText::from_escaped(escaped)))?;
        self.end(tag.name)
    }

    /// The finished text with its closing line break.
    pub(crate) fn finish(self) -> Result<String, WriteError> {
        let mut bytes = self.writer.into_inner();
        bytes.push(b'\n');
        String::from_utf8(bytes)
            .map_err(|error| WriteError::new(format!("the written text is not UTF-8: {error}")))
    }
}
