//! Pattern: Builder – the parts of a component that carry files and pictures (icons, screenshots, releases with artifacts), the
//! content rating and the foreign parts, as XML. Named attributes come first in a fixed order, then the other attributes in the order held.

use crate::extra_content::ContentRating;
use crate::writer::WriteError;
use crate::writer_component::{language_tag, translated};
use crate::writer_out::{Out, Tag};
use crate::writer_words as words;
use crate::{Artifact, Foreign, Icon, ReadLimits, Release, Screenshot};

pub(crate) fn icons(out: &mut Out, icons: &[Icon]) -> Result<(), WriteError> {
    for icon in icons {
        let tag = Tag::new("icon")
            .attribute("type", &icon.kind)
            .number("width", icon.width)
            .number("height", icon.height)
            .number("scale", icon.scale)
            .optional("fs-sha256", icon.fs_sha256.as_deref())
            .others(&icon.other_attributes);
        out.text(&tag, &icon.value)?;
    }
    Ok(())
}

pub(crate) fn screenshots(out: &mut Out, screenshots: &[Screenshot]) -> Result<(), WriteError> {
    if screenshots.is_empty() {
        return Ok(());
    }
    out.start(&Tag::new("screenshots"))?;
    for screenshot in screenshots {
        let tag = Tag::new("screenshot")
            .optional("type", screenshot.default.then_some("default"))
            .others(&screenshot.other_attributes);
        if screenshot.images.is_empty()
            && screenshot.caption.texts.is_empty()
            && screenshot.foreign.is_empty()
        {
            out.empty(&tag)?;
            continue;
        }
        out.start(&tag)?;
        for image in &screenshot.images {
            let tag = Tag::new("image")
                .optional("type", image.kind.as_deref())
                .number("width", image.width)
                .number("height", image.height)
                .optional("fs-sha256", image.fs_sha256.as_deref())
                .optional("fs-license", image.fs_license.as_deref())
                .optional("fs-source", image.fs_source.as_deref())
                .others(&image.other_attributes);
            out.text(&tag, &image.value)?;
        }
        translated(out, "caption", &screenshot.caption)?;
        for part in &screenshot.foreign {
            foreign(out, part)?;
        }
        out.end("screenshot")?;
    }
    out.end("screenshots")
}

pub(crate) fn releases(out: &mut Out, releases: &[Release]) -> Result<(), WriteError> {
    if releases.is_empty() {
        return Ok(());
    }
    out.start(&Tag::new("releases"))?;
    for release in releases {
        write_release(out, release)?;
    }
    out.end("releases")
}

fn write_release(out: &mut Out, release: &Release) -> Result<(), WriteError> {
    let tag = Tag::new("release")
        .optional("version", release.version.as_deref())
        .optional("type", release.kind.as_deref())
        .optional("date", release.date.as_deref())
        .optional("timestamp", release.timestamp.as_deref())
        .others(&release.other_attributes);
    if release.description.texts.is_empty()
        && release.artifacts.is_empty()
        && release.foreign.is_empty()
    {
        return out.empty(&tag);
    }
    out.start(&tag)?;
    for (language, markup) in &release.description.texts {
        out.markup(&language_tag("description", language.as_deref()), markup)?;
    }
    if !release.artifacts.is_empty() {
        out.start(&Tag::new("artifacts"))?;
        for artifact in &release.artifacts {
            write_artifact(out, artifact)?;
        }
        out.end("artifacts")?;
    }
    for part in &release.foreign {
        foreign(out, part)?;
    }
    out.end("release")
}

fn write_artifact(out: &mut Out, artifact: &Artifact) -> Result<(), WriteError> {
    let tag = Tag::new("artifact")
        .optional("type", artifact.kind.as_deref())
        .optional("platform", artifact.platform.as_deref())
        .optional("fs-format", artifact.fs_format.as_deref())
        .optional("fs-signature", artifact.fs_signature.as_deref())
        .others(&artifact.other_attributes);
    if artifact.locations.is_empty()
        && artifact.checksums.is_empty()
        && artifact.sizes.is_empty()
        && artifact.foreign.is_empty()
    {
        return out.empty(&tag);
    }
    out.start(&tag)?;
    for location in &artifact.locations {
        out.text(&Tag::new("location"), location)?;
    }
    for checksum in &artifact.checksums {
        out.text(
            &Tag::new("checksum").attribute("type", &checksum.kind),
            &checksum.value,
        )?;
    }
    // The text is the truth of a size: `bytes` is what the reader makes of it, and the check after writing refuses a size whose
    // `bytes` does not follow from its text.
    for size in &artifact.sizes {
        out.text(&Tag::new("size").attribute("type", &size.kind), &size.text)?;
    }
    for part in &artifact.foreign {
        foreign(out, part)?;
    }
    out.end("artifact")
}

/// A foreign part as it was read: name, attributes, its text first, then its children.
pub(crate) fn foreign(out: &mut Out, part: &Foreign) -> Result<(), WriteError> {
    foreign_at(out, part, 0)
}

/// A part `depth` levels below the first foreign one. Deeper than the reader keeps by default is refused before any recursion
/// can grow without bound.
fn foreign_at(out: &mut Out, part: &Foreign, depth: u32) -> Result<(), WriteError> {
    if depth > ReadLimits::DEFAULT_FOREIGN_DEPTH {
        return Err(WriteError::new(format!(
            "<{}> is nested deeper than the {} levels the reader keeps inside a foreign part",
            part.name,
            ReadLimits::DEFAULT_FOREIGN_DEPTH
        )));
    }
    let tag = Tag::new(&part.name).others(&part.attributes);
    if part.children.is_empty() {
        return out.text(&tag, &part.text);
    }
    out.start(&tag)?;
    if !part.text.is_empty() {
        out.text_only(&part.text)?;
    }
    for child in &part.children {
        foreign_at(out, child, depth + 1)?;
    }
    out.end(&part.name)
}

pub(crate) fn content_rating(out: &mut Out, rating: &ContentRating) -> Result<(), WriteError> {
    let tag = Tag::new("content_rating").optional(
        "type",
        Some(rating.scheme.as_str()).filter(|scheme| !scheme.is_empty()),
    );
    if rating.attributes.is_empty() {
        return out.empty(&tag);
    }
    out.start(&tag)?;
    for (id, level) in &rating.attributes {
        out.text(
            &Tag::new("content_attribute").attribute("id", id),
            words::content_level(level),
        )?;
    }
    out.end("content_rating")
}
