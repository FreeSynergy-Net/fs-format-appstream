//! Pattern: Value Object – the small parts of a component: url, icon, screenshot and image; plain data, no reading logic.

use crate::Translated;
use crate::extra_content::Foreign;

/// `<replaces><id fs-below="2.0" fs-kind="app">old-id</id></replaces>`: one component this one replaces. The attributes are held as written; what
/// they mean (a version bound, the kind of the old package) is for the consumer to check.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Replaced {
    /// The id of the old component (trimmed, not empty).
    pub id: String,
    /// `fs-below`: the first version that is NOT replaced; `None` when absent.
    pub below: Option<String>,
    /// `fs-kind`: what the old component was (`app`, `module`, `data`), as written; `None` when absent.
    pub kind: Option<String>,
    /// Attributes of `<id>` besides `fs-below` and `fs-kind`, as written.
    pub other_attributes: Vec<(String, String)>,
}

impl Replaced {
    /// A row for this id and nothing else.
    #[must_use]
    pub fn new(id: impl Into<String>) -> Self {
        Self {
            id: id.into(),
            below: None,
            kind: None,
            other_attributes: Vec::new(),
        }
    }
}

/// `<url type="homepage">https://...</url>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Url {
    /// The `type` attribute as written (`homepage`, `bugtracker`, ...).
    pub kind: String,
    /// The address as written.
    pub value: String,
}

impl Url {
    /// An address of this type.
    #[must_use]
    pub fn new(kind: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            value: value.into(),
        }
    }
}

/// `<icon type="remote" fs-sha256="...">URL</icon>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Icon {
    /// `type` (`remote`, `stock`, `cached`, ...) as written.
    pub kind: String,
    /// The text of the element (address or name).
    pub value: String,
    /// `width`.
    pub width: Option<u32>,
    /// `height`.
    pub height: Option<u32>,
    /// `scale` (for screens with a pixel ratio above 1); `None` when absent.
    pub scale: Option<u32>,
    /// `fs-sha256`: the hash of the file (only read, never verified here); an icon without one is never used by our consumers.
    pub fs_sha256: Option<String>,
    /// Attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
}

impl Icon {
    /// An icon of this type with this text and no further attributes.
    #[must_use]
    pub fn new(kind: impl Into<String>, value: impl Into<String>) -> Self {
        Self {
            kind: kind.into(),
            value: value.into(),
            width: None,
            height: None,
            scale: None,
            fs_sha256: None,
            other_attributes: Vec::new(),
        }
    }
}

/// `<screenshot>`: its images and caption.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Screenshot {
    /// `type="default"` is the main one.
    pub default: bool,
    /// `<image>` entries.
    pub images: Vec<Image>,
    /// `<caption>`.
    pub caption: Translated,
    /// Attributes of `<screenshot>` besides `type` (for example `environment`), as written.
    pub other_attributes: Vec<(String, String)>,
    /// Children besides `<image>` and `<caption>` (`<video>`, ...), kept whole.
    pub foreign: Vec<Foreign>,
}

impl Screenshot {
    /// A screenshot without images and caption.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// `<image type="source" fs-license="..." fs-source="...">URL</image>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Image {
    /// `type` (`source`, `thumbnail`) as written; `None` when absent.
    pub kind: Option<String>,
    /// The address.
    pub value: String,
    /// `width`.
    pub width: Option<u32>,
    /// `height`.
    pub height: Option<u32>,
    /// `fs-sha256`: the hash of the picture file (only read, never verified here).
    pub fs_sha256: Option<String>,
    /// `fs-license`: the licence of the picture.
    pub fs_license: Option<String>,
    /// `fs-source`: where the picture comes from.
    pub fs_source: Option<String>,
    /// Attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
}

impl Image {
    /// An image at this address and nothing else.
    #[must_use]
    pub fn new(value: impl Into<String>) -> Self {
        Self {
            kind: None,
            value: value.into(),
            width: None,
            height: None,
            fs_sha256: None,
            fs_license: None,
            fs_source: None,
            other_attributes: Vec::new(),
        }
    }
}
