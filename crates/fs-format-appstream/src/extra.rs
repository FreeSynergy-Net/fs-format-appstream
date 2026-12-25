//! Pattern: Value Object – the parts of an `AppStream` component beyond the first reader subset: developer, categories,
//! keywords, launchables, bundles, everything a component provides, content rating, languages, structured descriptions and the
//! foreign part that keeps every element this crate has no name for.
//!
//! Every struct that can grow is `#[non_exhaustive]` with a constructor. A word that `AppStream` lists is an enum with an `Other`
//! case holding the unknown word as written, so a new word in a file is kept and never refused.

use crate::Translated;

/// `<developer id="..."><name>...</name></developer>` (or the older `<developer_name>`).
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Developer {
    /// The `id` attribute (a domain name); `None` when absent or when only `<developer_name>` was written.
    pub id: Option<String>,
    /// The name in every language written.
    pub name: Translated,
}

impl Developer {
    /// A developer without id and name.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// One `<keyword>` with its language (`None` = without a language).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Keyword {
    /// `xml:lang` of the element.
    pub language: Option<String>,
    /// The keyword.
    pub value: String,
}

impl Keyword {
    /// A keyword in this language.
    #[must_use]
    pub fn new(language: Option<String>, value: impl Into<String>) -> Self {
        Self {
            language,
            value: value.into(),
        }
    }
}

/// The `type` of a `<launchable>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum LaunchableKind {
    /// `desktop-id`.
    DesktopId,
    /// `service`.
    Service,
    /// `cockpit-manifest`.
    CockpitManifest,
    /// `url`.
    Url,
    /// Any other word, as written.
    Other(String),
}

impl LaunchableKind {
    /// The kind written as `type="..."`.
    #[must_use]
    pub fn from_text(written: &str) -> Self {
        match written {
            "desktop-id" => Self::DesktopId,
            "service" => Self::Service,
            "cockpit-manifest" => Self::CockpitManifest,
            "url" => Self::Url,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// `<launchable type="desktop-id">org.example.App.desktop</launchable>`: how to start the component.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Launchable {
    /// The `type`.
    pub kind: LaunchableKind,
    /// The text of the element.
    pub value: String,
}

impl Launchable {
    /// A launchable of this kind.
    #[must_use]
    pub fn new(kind: LaunchableKind, value: impl Into<String>) -> Self {
        Self {
            kind,
            value: value.into(),
        }
    }
}

/// The `type` of a `<bundle>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum BundleKind {
    /// `flatpak`.
    Flatpak,
    /// `snap`.
    Snap,
    /// `appimage`.
    AppImage,
    /// `tarball`.
    Tarball,
    /// `cabinet`.
    Cabinet,
    /// `package`.
    Package,
    /// Any other word, as written.
    Other(String),
}

impl BundleKind {
    /// The kind written as `type="..."`.
    #[must_use]
    pub fn from_text(written: &str) -> Self {
        match written {
            "flatpak" => Self::Flatpak,
            "snap" => Self::Snap,
            "appimage" => Self::AppImage,
            "tarball" => Self::Tarball,
            "cabinet" => Self::Cabinet,
            "package" => Self::Package,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// `<bundle type="flatpak" runtime="..." sdk="...">app/org.example.App/x86_64/stable</bundle>`.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Bundle {
    /// The `type`.
    pub kind: BundleKind,
    /// The text of the element (the bundle identifier).
    pub value: String,
    /// `runtime` (Flatpak).
    pub runtime: Option<String>,
    /// `sdk` (Flatpak).
    pub sdk: Option<String>,
    /// Attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
}

impl Bundle {
    /// A bundle of this kind with this identifier.
    #[must_use]
    pub fn new(kind: BundleKind, value: impl Into<String>) -> Self {
        Self {
            kind,
            value: value.into(),
            runtime: None,
            sdk: None,
            other_attributes: Vec::new(),
        }
    }
}

/// What a `<provides>` child names.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ProvidedKind {
    /// `<mediatype>`.
    MediaType,
    /// `<id>` (another component id).
    Id,
    /// `<binary>`.
    Binary,
    /// `<library>`.
    Library,
    /// `<python3>`.
    Python3,
    /// `<dbus>`.
    Dbus,
    /// `<firmware>`.
    Firmware,
    /// `<font>`.
    Font,
    /// `<modalias>`.
    Modalias,
    /// `<codec>`.
    Codec,
    /// Any other element name, as written.
    Other(String),
}

impl ProvidedKind {
    /// The kind from the element name.
    #[must_use]
    pub fn from_element(name: &str) -> Self {
        match name {
            "mediatype" => Self::MediaType,
            "id" => Self::Id,
            "binary" => Self::Binary,
            "library" => Self::Library,
            "python3" => Self::Python3,
            "dbus" => Self::Dbus,
            "firmware" => Self::Firmware,
            "font" => Self::Font,
            "modalias" => Self::Modalias,
            "codec" => Self::Codec,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// One child of `<provides>`: what the component brings (a media type, a binary, a library, a D-Bus name, ...).
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Provided {
    /// What kind of thing it is.
    pub kind: ProvidedKind,
    /// The text of the element.
    pub value: String,
    /// Attributes (for example `type="system"` of `<dbus>`), as written.
    pub attributes: Vec<(String, String)>,
}

impl Provided {
    /// A provided thing of this kind.
    #[must_use]
    pub fn new(kind: ProvidedKind, value: impl Into<String>) -> Self {
        Self {
            kind,
            value: value.into(),
            attributes: Vec::new(),
        }
    }
}
