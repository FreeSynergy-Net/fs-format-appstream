//! Pattern: Value Object – releases and their artifacts (file, platform, checksums, sizes, our `fs-*` attributes).

use crate::{Foreign, Translated};

/// `<release>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Release {
    /// `version`; `None` when the release has none (the release is still returned, the caller decides).
    pub version: Option<String>,
    /// `type` (`stable`, `development`, ...) as written; `None` when absent.
    pub kind: Option<String>,
    /// `date` exactly as written (not parsed here: the specification allows an ISO date with a time).
    pub date: Option<String>,
    /// `timestamp` (seconds since the epoch) exactly as written, kept apart from `date`; not parsed here.
    pub timestamp: Option<String>,
    /// `<description>`, markup kept.
    pub description: Translated,
    /// `<artifacts>` of this release.
    pub artifacts: Vec<Artifact>,
    /// Attributes not named above (for example `urgency`), as written.
    pub other_attributes: Vec<(String, String)>,
    /// Child elements this crate has no name for (`<url>`, `<issues>`, ...), kept whole.
    pub foreign: Vec<Foreign>,
}

impl Release {
    /// A release of this version (`None` = written without one) and nothing else.
    #[must_use]
    pub fn new(version: Option<String>) -> Self {
        Self {
            version,
            kind: None,
            date: None,
            timestamp: None,
            description: Translated::new(),
            artifacts: Vec::new(),
            other_attributes: Vec::new(),
            foreign: Vec::new(),
        }
    }
}

/// `<artifact type="binary" platform="x86_64-linux-gnu" fs-format="rpm" fs-signature="...">`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Artifact {
    /// `type` (`binary`, `source`) as written.
    pub kind: Option<String>,
    /// `platform`.
    pub platform: Option<String>,
    /// `<location>` addresses.
    pub locations: Vec<String>,
    /// `<checksum>` entries (a type is kept as written, also an unknown one).
    pub checksums: Vec<Checksum>,
    /// `<size>` entries.
    pub sizes: Vec<Size>,
    /// `fs-format`: the delivery format (`rpm`, `deb`, `exe`, ...).
    pub fs_format: Option<String>,
    /// `fs-signature`: address of the detached signature (only read, never verified here).
    pub fs_signature: Option<String>,
    /// Attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
    /// Child elements this crate has no name for (anything but `<location>`, `<checksum>`, `<size>`), kept whole as everywhere else.
    pub foreign: Vec<Foreign>,
}

impl Artifact {
    /// An artifact without any attribute.
    #[must_use]
    pub fn new() -> Self {
        Self {
            kind: None,
            platform: None,
            locations: Vec::new(),
            checksums: Vec::new(),
            sizes: Vec::new(),
            fs_format: None,
            fs_signature: None,
            other_attributes: Vec::new(),
            foreign: Vec::new(),
        }
    }
}

impl Default for Artifact {
    fn default() -> Self {
        Self::new()
    }
}

/// `<checksum type="sha256">...</checksum>`. Only read, never verified here.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Checksum {
    /// The `type` as written (`sha256`, `sha512`, ...).
    pub kind: String,
    /// The hex text.
    pub value: String,
}

impl Checksum {
    /// A checksum of this type.
    #[must_use]
    pub fn new(kind: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            value: value.into(),
        }
    }
}

/// `<size type="download">12345</size>` (`download` or `installed`), in bytes. A text that is not a number is kept in `text`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Size {
    /// The `type` as written.
    pub kind: String,
    /// Bytes; `None` when the text is not a whole number.
    pub bytes: Option<u64>,
    /// The text as written (trimmed).
    pub text: String,
}

impl Size {
    /// A size of this type from its text; `bytes` is `None` when the text is not a whole number.
    #[must_use]
    pub fn from_text(kind: impl Into<String>, text: &str) -> Self {
        let text = text.trim();
        Self {
            kind: kind.into(),
            bytes: text.parse().ok(),
            text: text.to_owned(),
        }
    }
}
