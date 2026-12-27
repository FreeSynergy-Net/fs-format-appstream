//! Pattern: Guard – the written text is read back with the bounded reader and compared with the data, field by field; a difference
//! refuses the write, so the writer never drops or changes data without a word.
//!
//! The comparison names every field of [`Component`] (an exhaustive pattern): a field added later does not compile here until the
//! writer has been taught it.

use crate::reader::{read_collection, read_component};
use crate::writer::WriteError;
use crate::{Collection, Component, ReadLimits};

/// Reads `written` back (one metainfo file) and compares it with `component`; `warnings` are not compared.
pub(crate) fn check_component(written: &str, component: &Component) -> Result<(), WriteError> {
    let read = read_component(written, &ReadLimits::untrusted()).map_err(|error| {
        WriteError::new(format!(
            "the written component cannot be read back: {error}"
        ))
    })?;
    match first_difference(component, &read) {
        None => Ok(()),
        Some(field) => Err(WriteError::new(format!(
            "`{field}` cannot be written so that it reads back the same (the docs of `write_component` list why that happens)"
        ))),
    }
}

/// Reads the root alone back and compares its attributes with `collection`.
pub(crate) fn check_root(written: &str, collection: &Collection) -> Result<(), WriteError> {
    let read = read_collection(written, &ReadLimits::untrusted()).map_err(|error| {
        WriteError::new(format!("the written root cannot be read back: {error}"))
    })?;
    let fields = [
        ("version", read.version == collection.version),
        ("origin", read.origin == collection.origin),
        ("fs_serial", read.fs_serial == collection.fs_serial),
        ("fs_expires", read.fs_expires == collection.fs_expires),
        (
            "other_attributes",
            read.other_attributes == collection.other_attributes,
        ),
    ];
    match fields.into_iter().find(|(_, same)| !same) {
        None => Ok(()),
        Some((field, _)) => Err(WriteError::new(format!(
            "the root attribute field `{field}` cannot be written so that it reads back the same"
        ))),
    }
}

/// The name of the first field in which `read` differs from `held`; `None` when they are the same (`warnings` aside).
fn first_difference(held: &Component, read: &Component) -> Option<&'static str> {
    let Component {
        id,
        kind,
        name,
        summary,
        description,
        project_license,
        urls,
        icons,
        screenshots,
        releases,
        media_types,
        extends,
        replaces,
        relations,
        custom,
        warnings: _,
        developer,
        metadata_license,
        categories,
        keywords,
        launchables,
        bundles,
        provides,
        content_ratings,
        languages,
        pkgnames,
        source_pkgname,
        description_blocks,
        metadata,
        foreign,
    } = held;
    let fields = [
        ("id", *id == read.id),
        ("kind", *kind == read.kind),
        ("name", *name == read.name),
        ("summary", *summary == read.summary),
        ("description", *description == read.description),
        ("project_license", *project_license == read.project_license),
        ("urls", *urls == read.urls),
        ("icons", *icons == read.icons),
        ("screenshots", *screenshots == read.screenshots),
        ("releases", *releases == read.releases),
        ("media_types", *media_types == read.media_types),
        ("extends", *extends == read.extends),
        ("replaces", *replaces == read.replaces),
        ("relations", *relations == read.relations),
        ("custom", *custom == read.custom),
        ("developer", *developer == read.developer),
        (
            "metadata_license",
            *metadata_license == read.metadata_license,
        ),
        ("categories", *categories == read.categories),
        ("keywords", *keywords == read.keywords),
        ("launchables", *launchables == read.launchables),
        ("bundles", *bundles == read.bundles),
        ("provides", *provides == read.provides),
        ("content_ratings", *content_ratings == read.content_ratings),
        ("languages", *languages == read.languages),
        ("pkgnames", *pkgnames == read.pkgnames),
        ("source_pkgname", *source_pkgname == read.source_pkgname),
        (
            "description_blocks",
            *description_blocks == read.description_blocks,
        ),
        ("metadata", *metadata == read.metadata),
        ("foreign", *foreign == read.foreign),
    ];
    fields
        .into_iter()
        .find(|(_, same)| !same)
        .map(|(field, _)| field)
}
