//! Pattern: Strategy – the one escaping rule and the name check of the writer.
//!
//! Escaping rule (the same for every value, so the same data always gives the same bytes):
//! 1. In text: `&` as `&amp;`, `<` as `&lt;`, `>` as `&gt;`, a carriage return as `&#13;` (a parser would turn a bare one into `\n`).
//! 2. In attribute values (always in double quotes): the same plus `"` as `&quot;`, tab as `&#9;`, line feed as `&#10;` (a parser
//!    would turn them into blanks); `'` stays as it is.
//! 3. A character that XML 1.0 does not allow at all (the control characters below U+0020 other than tab, line feed and carriage
//!    return, and U+FFFE, U+FFFF) is REFUSED with an error: XML has no way to write it, not even as a reference.
//! 4. Description markup is XML already: it is written as held, after a check that it is one well-formed fragment.

use roxmltree::{Document, ParsingOptions};

use crate::writer::WriteError;

/// A character that XML 1.0 cannot carry in any form.
fn not_allowed(character: char) -> bool {
    matches!(character, '\u{0}'..='\u{8}' | '\u{B}' | '\u{C}' | '\u{E}'..='\u{1F}' | '\u{FFFE}' | '\u{FFFF}')
}

fn refused(character: char) -> WriteError {
    WriteError::new(format!(
        "the character U+{:04X} cannot be written in XML 1.0",
        u32::from(character)
    ))
}

/// Text content escaped by rule 1 of the module docs.
pub(crate) fn escape_text(value: &str) -> Result<String, WriteError> {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '\r' => out.push_str("&#13;"),
            other if not_allowed(other) => return Err(refused(other)),
            other => out.push(other),
        }
    }
    Ok(out)
}

/// An attribute value escaped by rule 2 of the module docs.
pub(crate) fn escape_attribute(value: &str) -> Result<String, WriteError> {
    let mut out = String::with_capacity(value.len());
    for character in value.chars() {
        match character {
            '&' => out.push_str("&amp;"),
            '<' => out.push_str("&lt;"),
            '>' => out.push_str("&gt;"),
            '"' => out.push_str("&quot;"),
            '\t' => out.push_str("&#9;"),
            '\n' => out.push_str("&#10;"),
            '\r' => out.push_str("&#13;"),
            other if not_allowed(other) => return Err(refused(other)),
            other => out.push(other),
        }
    }
    Ok(out)
}

fn name_start(character: char) -> bool {
    matches!(character,
        'A'..='Z' | '_' | 'a'..='z' | '\u{C0}'..='\u{D6}' | '\u{D8}'..='\u{F6}' | '\u{F8}'..='\u{2FF}'
        | '\u{370}'..='\u{37D}' | '\u{37F}'..='\u{1FFF}' | '\u{200C}'..='\u{200D}' | '\u{2070}'..='\u{218F}'
        | '\u{2C00}'..='\u{2FEF}' | '\u{3001}'..='\u{D7FF}' | '\u{F900}'..='\u{FDCF}' | '\u{FDF0}'..='\u{FFFD}'
        | '\u{10000}'..='\u{EFFFF}')
}

fn name_rest(character: char) -> bool {
    name_start(character)
        || matches!(character, '-' | '.' | '0'..='9' | '\u{B7}' | '\u{300}'..='\u{36F}' | '\u{203F}'..='\u{2040}')
}

/// An XML name without a prefix (no `:`).
fn plain_name(name: &str) -> bool {
    let mut characters = name.chars();
    characters.next().is_some_and(name_start) && characters.all(name_rest)
}

pub(crate) fn check_element_name(name: &str) -> Result<(), WriteError> {
    if plain_name(name) {
        Ok(())
    } else {
        Err(WriteError::new(format!(
            "`{name}` is not an element name XML allows (without a prefix)"
        )))
    }
}

/// An attribute name is a plain name or `xml:` with a plain name (the one prefix that needs no declaration).
pub(crate) fn check_attribute_name(name: &str) -> Result<(), WriteError> {
    if plain_name(name) || name.strip_prefix("xml:").is_some_and(plain_name) {
        Ok(())
    } else {
        Err(WriteError::new(format!(
            "`{name}` is not an attribute name XML allows (a plain name or `xml:` with one)"
        )))
    }
}

pub(crate) fn check_markup(element: &str, markup: &str) -> Result<(), WriteError> {
    let options = ParsingOptions {
        allow_dtd: false,
        ..ParsingOptions::default()
    };
    Document::parse_with_options(&format!("<fragment>{markup}</fragment>"), options)
        .map(|_| ())
        .map_err(|error| {
            WriteError::new(format!(
                "the markup of <{element}> is not one well-formed XML fragment: {error}"
            ))
        })
}
