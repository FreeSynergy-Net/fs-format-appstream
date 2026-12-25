//! Pattern: Strategy – the word `AppStream` writes for each named case of the enums of this crate (the reverse of their
//! `from_text`); an `Other` case is written as held.

use crate::extra::{BundleKind, LaunchableKind, ProvidedKind};
use crate::extra_content::ContentLevel;
use crate::{Compare, ComponentKind, RelationKind};

pub(crate) fn component_kind(kind: &ComponentKind) -> &str {
    match kind {
        ComponentKind::Generic => "generic",
        ComponentKind::DesktopApplication => "desktop-application",
        ComponentKind::ConsoleApplication => "console-application",
        ComponentKind::WebApplication => "web-application",
        ComponentKind::Addon => "addon",
        ComponentKind::Service => "service",
        ComponentKind::Runtime => "runtime",
        ComponentKind::Other(written) => written,
    }
}

pub(crate) fn launchable_kind(kind: &LaunchableKind) -> &str {
    match kind {
        LaunchableKind::DesktopId => "desktop-id",
        LaunchableKind::Service => "service",
        LaunchableKind::CockpitManifest => "cockpit-manifest",
        LaunchableKind::Url => "url",
        LaunchableKind::Other(written) => written,
    }
}

pub(crate) fn bundle_kind(kind: &BundleKind) -> &str {
    match kind {
        BundleKind::Flatpak => "flatpak",
        BundleKind::Snap => "snap",
        BundleKind::AppImage => "appimage",
        BundleKind::Tarball => "tarball",
        BundleKind::Cabinet => "cabinet",
        BundleKind::Package => "package",
        BundleKind::Other(written) => written,
    }
}

/// The element name of a `<provides>` child.
pub(crate) fn provided_element(kind: &ProvidedKind) -> &str {
    match kind {
        ProvidedKind::MediaType => "mediatype",
        ProvidedKind::Id => "id",
        ProvidedKind::Binary => "binary",
        ProvidedKind::Library => "library",
        ProvidedKind::Python3 => "python3",
        ProvidedKind::Dbus => "dbus",
        ProvidedKind::Firmware => "firmware",
        ProvidedKind::Font => "font",
        ProvidedKind::Modalias => "modalias",
        ProvidedKind::Codec => "codec",
        ProvidedKind::Other(written) => written,
    }
}

/// The element name of a relation block.
pub(crate) fn relation_block(kind: &RelationKind) -> &'static str {
    match kind {
        RelationKind::Requires => "requires",
        RelationKind::Recommends => "recommends",
        RelationKind::Supports => "supports",
    }
}

pub(crate) fn compare(compare: &Compare) -> &str {
    match compare {
        Compare::Eq => "eq",
        Compare::Ne => "ne",
        Compare::Lt => "lt",
        Compare::Gt => "gt",
        Compare::Le => "le",
        Compare::Ge => "ge",
        Compare::Other(written) => written,
    }
}

pub(crate) fn content_level(level: &ContentLevel) -> &str {
    match level {
        ContentLevel::None => "none",
        ContentLevel::Mild => "mild",
        ContentLevel::Moderate => "moderate",
        ContentLevel::Intense => "intense",
        ContentLevel::Other(written) => written,
    }
}
