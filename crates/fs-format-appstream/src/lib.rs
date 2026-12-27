//! Pattern: Adapter – reads `AppStream` XML (a collection and a single metainfo file) into typed data; the port [`Metainfo`]
//! (a trait) lets the reader be swapped later without any consumer changing.
//!
//! Standard: freedesktop `AppStream` (collection metadata, `<custom>` for extensions). This crate is only the FORMAT
//! level; the mapping to package offers (kind, format, version, "fits this machine") stays with the package module.
//!
//! # What is read, and what is not
//! The reader returns the typed view of what the file says, and keeps what it has no name for:
//! the root attributes of `<components>` (all kept; `fs-serial` and `fs-expires` as numbers); per `<component>` the `type`, `<id>`,
//! `<name>`, `<summary>`, `<description>` (markup kept, and as paragraphs and lists in `description_blocks`), `<project_license>`,
//! `<metadata_license>`, `<developer>` or the older `<developer_name>`, `<url>`, `<icon>` of every type (with `width`, `height`,
//! `scale`), `<screenshots>` (images of every type, captions, the other attributes and the other children), `<releases>` with
//! `<artifacts>` (and the other attributes and children of a release), every child of `<provides>`, `<extends>`,
//! `<requires>`/`<recommends>`/`<supports>`, `<categories>`, `<keywords>`, `<launchable>`, `<bundle>`, `<content_rating>`,
//! `<languages>`, `<pkgname>`, `<source_pkgname>`, `<metadata>` values and every `<custom><value key>` (several per key).
//! Every other child element of a component (`<branding>`, `<kudos>`, `<mimetypes>`, `<agreement>`, ...) is kept whole in
//! `Component::foreign` (name, attributes, text, children down to `ReadLimits::max_foreign_depth`); a child below that depth is
//! not kept and is named in `warnings`. The same rule holds below `<release>`, `<artifact>` and `<screenshot>` (`foreign` of each). All attributes of the root, `<icon>`, `<image>`, `<bundle>` and `<artifact>` are kept,
//! including our `fs-*` ones.
//! NOT delivered: the attributes of `<url>` and `<checksum>` and `<size>` (only `type` is delivered), the attributes of `<screenshot>`
//! are kept in `other_attributes`, those of relation entries (besides `version` and `compare`), comments and processing
//! instructions, and the inner structure of `<description>` beyond paragraphs and lists (flattened to text).
//! What cannot be read is reported, not hidden: a component without `<id>` is listed in `Collection::errors`; a release
//! without `version`, a number that is not a number and a `<value>` without `key` are named in `Component::warnings`.
//!
//! # What is written
//! [`write_collection`] and [`write_component`] write the typed data back as `AppStream` XML (a collection file and a single
//! metainfo file), byte-stable: the same data always gives the same bytes (fixed element and attribute order, fixed escaping,
//! XML declaration, two blanks per level, `\n` line breaks, a closing `\n`). Everything the reader delivers above is written,
//! `Component::foreign` included. Each component is read back with the bounded reader after writing and compared field by field:
//! data that would read back different (a text the reader trims, `media_types` beside `provides`, `description_blocks` beside
//! `description`, a character XML cannot carry) is REFUSED with a [`WriteError`] naming the field, never dropped. Not written:
//! `Collection::errors` (a collection with errors is refused) and `Component::warnings` (they describe a reading, not data).
//! The writer is separate from the reader and uses `quick-xml`.
//!
//! # What is not checked
//! Checksums (`<checksum>`, `fs-sha256`) and signatures (`fs-signature`) are only READ as text, never verified. `UnlimitedMetainfo` (only with the Cargo feature `unlimited`, off by default) sets no size limit and is only for text that is already bounded. [`LimitedMetainfo`] (its `default()` keeps the limits for foreign data) with [`ReadLimits`]
//! (for example [`ReadLimits::untrusted`]) refuses text over the byte limit and stops at the node limit. A file with a DOCTYPE is
//! always refused (protects against entity attacks).
//!
//! The reader `LimitedMetainfo` (roxmltree, the limits for foreign data by default) is the first adapter of the port.
#![deny(missing_docs)]

mod component;
mod component_parts;
mod error;
mod extra;
mod extra_content;
mod limits;
mod port;
mod reader;
mod reader_extra;
mod reader_release;
mod relation;
mod release;
mod spec;
mod text;
mod version_order;
mod version_segments;
mod writer;
mod writer_check;
mod writer_component;
mod writer_escape;
mod writer_out;
mod writer_parts;
mod writer_words;

pub use component::{Collection, Component, ComponentKind};
pub use component_parts::{Icon, Image, Replaced, Screenshot, Url};
pub use error::{ComponentError, ReadError};
pub use extra::{
    Bundle, BundleKind, Developer, Keyword, Launchable, LaunchableKind, Provided, ProvidedKind,
};
pub use extra_content::{
    ContentLevel, ContentRating, Described, DescriptionBlock, Foreign, Language,
};
pub use limits::{LimitAboveCeiling, LimitedMetainfo, ReadLimits};
pub use port::Metainfo;
#[cfg(feature = "unlimited")]
pub use reader::UnlimitedMetainfo;
pub use relation::{Compare, Relation, RelationItem, RelationKind};
pub use release::{Artifact, Checksum, Release, Size};
pub use spec::{SpecError, node, spec};
pub use text::{Custom, Translated, flat_text};
pub use version_order::{VersionOrder, VersionOrderError};
pub use writer::{WriteError, write_collection, write_component};
