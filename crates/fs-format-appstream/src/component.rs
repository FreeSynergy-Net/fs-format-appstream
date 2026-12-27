//! Pattern: Value Object – the format view of a collection and its components; plain data, no reading logic.
//!
//! Every struct that can grow is `#[non_exhaustive]` with a constructor, so a new field is not a breaking change.
//! Attributes this crate does not name are kept in `other_attributes` on the root, icons, images and artifacts only; see the crate docs for what is not delivered.

use crate::extra::{Bundle, Developer, Keyword, Launchable, Provided};
use crate::extra_content::{ContentRating, Described, Foreign, Language};
use crate::{
    Custom, Icon, Relation, Release, Replaced, Screenshot, Translated, Url, error::ComponentError,
};

/// A collection (`<components>`): the root attributes, the components that could be read and the ones that could not.
#[derive(Debug, Clone, PartialEq, Eq, Default)]
#[non_exhaustive]
pub struct Collection {
    /// `version` of the root.
    pub version: Option<String>,
    /// `origin` of the root.
    pub origin: Option<String>,
    /// `fs-serial`: counts up with every published catalog; an older one than seen before is a rollback.
    pub fs_serial: Option<u64>,
    /// `fs-expires`: Unix seconds after which the catalog is stale.
    pub fs_expires: Option<u64>,
    /// Root attributes not named above, as written.
    pub other_attributes: Vec<(String, String)>,
    /// The components that could be read, in file order.
    pub components: Vec<Component>,
    /// The components that could not be read, with the reason (never dropped silently).
    pub errors: Vec<ComponentError>,
}

impl Collection {
    /// An empty collection.
    #[must_use]
    pub fn new() -> Self {
        Self::default()
    }
}

/// The `type` of a component. An unknown value is kept (`Other`), it is not an error: the caller decides what to do with it.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub enum ComponentKind {
    /// `generic`.
    Generic,
    /// `desktop-application`.
    DesktopApplication,
    /// `console-application`.
    ConsoleApplication,
    /// `web-application`.
    WebApplication,
    /// `addon`.
    Addon,
    /// `service`.
    Service,
    /// `runtime`.
    Runtime,
    /// Any other value, as written.
    Other(String),
}

impl ComponentKind {
    /// The kind written as `type="..."`; an unknown word becomes `Other`.
    #[must_use]
    pub fn from_text(written: &str) -> Self {
        match written {
            "generic" => Self::Generic,
            "desktop-application" => Self::DesktopApplication,
            "console-application" => Self::ConsoleApplication,
            "web-application" => Self::WebApplication,
            "addon" => Self::Addon,
            "service" => Self::Service,
            "runtime" => Self::Runtime,
            other => Self::Other(other.to_owned()),
        }
    }
}

/// A component (`<component>`): one program, module, addon or service.
#[derive(Debug, Clone, PartialEq, Eq)]
#[non_exhaustive]
pub struct Component {
    /// `<id>`.
    pub id: String,
    /// The `type` attribute; `Generic` when absent (the `AppStream` default).
    pub kind: ComponentKind,
    /// `<name>`.
    pub name: Translated,
    /// `<summary>`.
    pub summary: Translated,
    /// `<description>`, markup kept.
    pub description: Translated,
    /// `<project_license>`.
    pub project_license: Option<String>,
    /// `<url type="...">` entries.
    pub urls: Vec<Url>,
    /// `<icon>` entries.
    pub icons: Vec<Icon>,
    /// `<screenshots>` entries.
    pub screenshots: Vec<Screenshot>,
    /// `<releases>` entries, in file order.
    pub releases: Vec<Release>,
    /// `<provides><mediatype>` values.
    pub media_types: Vec<String>,
    /// `<extends>` ids.
    pub extends: Vec<String>,
    /// `<replaces><id>` rows: the components this one replaces, in file order.
    pub replaces: Vec<Replaced>,
    /// `requires`, `recommends` and `supports` blocks.
    pub relations: Vec<Relation>,
    /// `<custom>` values (also our `fs:` ones), several per key allowed.
    pub custom: Custom,
    /// What the reader had to skip or could not read in this component (a `<value>` without `key`, a number that is not a number);
    /// the component itself is still returned.
    pub warnings: Vec<String>,
    /// `<developer>` (or the older `<developer_name>`).
    pub developer: Option<Developer>,
    /// `<metadata_license>`.
    pub metadata_license: Option<String>,
    /// `<categories><category>` values.
    pub categories: Vec<String>,
    /// `<keywords><keyword>` values with their language.
    pub keywords: Vec<Keyword>,
    /// `<launchable>` entries.
    pub launchables: Vec<Launchable>,
    /// `<bundle>` entries.
    pub bundles: Vec<Bundle>,
    /// Every child of `<provides>`, of every kind (`media_types` keeps the media types alone, as before).
    pub provides: Vec<Provided>,
    /// `<content_rating>` entries.
    pub content_ratings: Vec<ContentRating>,
    /// `<languages><lang>` entries.
    pub languages: Vec<Language>,
    /// `<pkgname>` values (the distribution packages of this component).
    pub pkgnames: Vec<String>,
    /// `<source_pkgname>`.
    pub source_pkgname: Option<String>,
    /// The `<description>` as paragraphs and lists, per language (the markup form stays in `description`).
    pub description_blocks: Described,
    /// `<metadata><value key>` pairs (not `<custom>`).
    pub metadata: Custom,
    /// Child elements this crate has no name for (`<branding>`, `<kudos>`, `<mimetypes>`, ...), kept whole.
    pub foreign: Vec<Foreign>,
}

impl Component {
    /// A component with this id and kind and nothing else.
    #[must_use]
    pub fn new(id: impl Into<String>, kind: ComponentKind) -> Self {
        Self {
            id: id.into(),
            kind,
            name: Translated::new(),
            summary: Translated::new(),
            description: Translated::new(),
            project_license: None,
            urls: Vec::new(),
            icons: Vec::new(),
            screenshots: Vec::new(),
            releases: Vec::new(),
            media_types: Vec::new(),
            extends: Vec::new(),
            replaces: Vec::new(),
            relations: Vec::new(),
            custom: Custom::new(),
            warnings: Vec::new(),
            developer: None,
            metadata_license: None,
            categories: Vec::new(),
            keywords: Vec::new(),
            launchables: Vec::new(),
            bundles: Vec::new(),
            provides: Vec::new(),
            content_ratings: Vec::new(),
            languages: Vec::new(),
            pkgnames: Vec::new(),
            source_pkgname: None,
            description_blocks: Described::new(),
            metadata: Custom::new(),
            foreign: Vec::new(),
        }
    }
}
