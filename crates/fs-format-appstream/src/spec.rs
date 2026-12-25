//! The declaration of this format as the format graph asks for it: `spec()` reads the DATA shipped with the package.
//!
//! Pattern: Value Object read from data (decision f10 of the format wave: the truth of a format node is the declaration in the format's
//! own signed package; Rust does not repeat it). The file is `data/format.toml`, compiled in; a file that does not parse is an error the
//! tests turn red, never a half-filled declaration.

use fs_kernel_formats::{Ending, FamilyKey, FormatNode, FormatSpec, KindKey, NodeKey, Openness};
use fs_kernel_types::{CheckedName, MediaType};
use serde::Deserialize;

const DATA: &str = include_str!("../data/format.toml");

/// What is wrong with the shipped declaration.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum SpecError {
    /// The file is not valid TOML of the expected shape.
    Unreadable(String),
    /// A word of the file is not a valid name (`what`: which field, `word`: the text).
    BadWord {
        /// The field.
        what: &'static str,
        /// The text.
        word: String,
    },
}

impl std::fmt::Display for SpecError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::Unreadable(why) => write!(f, "the shipped declaration is unreadable: {why}"),
            Self::BadWord { what, word } => {
                write!(f, "the shipped declaration has a bad {what}: {word}")
            }
        }
    }
}

impl std::error::Error for SpecError {}

#[derive(Deserialize)]
struct File {
    format: Format,
}

#[derive(Deserialize)]
struct Format {
    key: String,
    families: Vec<String>,
    media_types: Vec<String>,
    endings: Vec<String>,
    reads: bool,
    writes: bool,
    shapes: Vec<String>,
    standard: String,
    open: String,
    open_reason: String,
    loses: Vec<String>,
}

fn parsed() -> Result<Format, SpecError> {
    toml::from_str::<File>(DATA)
        .map(|f| f.format)
        .map_err(|e| SpecError::Unreadable(e.to_string()))
}

/// The declaration of this format: media types, endings, direction, shape, openness and the families it asks to hang under.
///
/// # Errors
/// [`SpecError`] when the shipped file is not valid (the tests of this crate keep it valid).
pub fn spec() -> Result<FormatSpec, SpecError> {
    let d = parsed()?;
    let first = d.media_types.first().ok_or(SpecError::BadWord {
        what: "media_types",
        word: String::new(),
    })?;
    let mut spec = FormatSpec::new(media(first)?);
    spec.endings = d
        .endings
        .iter()
        .map(|e| {
            Ending::new(e).ok_or_else(|| SpecError::BadWord {
                what: "endings",
                word: e.clone(),
            })
        })
        .collect::<Result<_, _>>()?;
    spec.reads = d.reads;
    spec.writes = d.writes;
    spec.shapes = d
        .shapes
        .iter()
        .map(|s| {
            KindKey::parse(s).map_err(|_| SpecError::BadWord {
                what: "shapes",
                word: s.clone(),
            })
        })
        .collect::<Result<_, _>>()?;
    spec.standard = d.standard;
    spec.open = Openness::from_word(&d.open);
    spec.open_reason = d.open_reason;
    spec.loses = d.loses;
    spec.families = d
        .families
        .iter()
        .map(|f| family(f))
        .collect::<Result<_, _>>()?;
    Ok(spec)
}

/// This format as a node of the graph, with every media type the file names (a claim the graph checks against the directory).
///
/// # Errors
/// [`SpecError`] as for [`spec`].
pub fn node() -> Result<FormatNode, SpecError> {
    let d = parsed()?;
    let key = NodeKey::new(&d.key).ok_or(SpecError::BadWord {
        what: "key",
        word: d.key.clone(),
    })?;
    let mut node = spec()?.to_node(key);
    node.media_types = d
        .media_types
        .iter()
        .map(|m| media(m))
        .collect::<Result<_, _>>()?;
    Ok(node)
}

fn media(text: &str) -> Result<MediaType, SpecError> {
    MediaType::new(text).ok_or_else(|| SpecError::BadWord {
        what: "media_types",
        word: text.to_owned(),
    })
}

fn family(text: &str) -> Result<FamilyKey, SpecError> {
    FamilyKey::new(text).ok_or_else(|| SpecError::BadWord {
        what: "families",
        word: text.to_owned(),
    })
}
