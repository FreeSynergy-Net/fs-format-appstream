//! Pattern: Builder – one `<component>` as XML, its children in one fixed order (the order of the fields of [`Component`], grouped
//! as `AppStream` files usually are). Releases, pictures and foreign parts are in `writer_parts`.

use crate::extra::{Bundle, Developer, Keyword, Launchable, Provided};
use crate::extra_content::Language;
use crate::writer::WriteError;
use crate::writer_out::{Out, Tag};
use crate::writer_parts as parts;
use crate::writer_words as words;
use crate::{Component, Custom, Relation, Replaced, Translated};

/// Writes `component`. `media_types` is not written on its own: it is the media type part of `provides`, and the check after
/// writing refuses a component where the two disagree.
pub(crate) fn component(out: &mut Out, component: &Component) -> Result<(), WriteError> {
    out.start(&Tag::new("component").attribute("type", words::component_kind(&component.kind)))?;
    out.text(&Tag::new("id"), &component.id)?;
    translated(out, "name", &component.name)?;
    translated(out, "summary", &component.summary)?;
    for (language, markup) in &component.description.texts {
        out.markup(&language_tag("description", language.as_deref()), markup)?;
    }
    if let Some(developer) = &component.developer {
        write_developer(out, developer)?;
    }
    optional_text(out, "project_license", component.project_license.as_deref())?;
    optional_text(
        out,
        "metadata_license",
        component.metadata_license.as_deref(),
    )?;
    for url in &component.urls {
        out.text(&Tag::new("url").attribute("type", &url.kind), &url.value)?;
    }
    parts::icons(out, &component.icons)?;
    for launchable in &component.launchables {
        write_launchable(out, launchable)?;
    }
    for bundle in &component.bundles {
        write_bundle(out, bundle)?;
    }
    list(out, "categories", "category", &component.categories)?;
    keywords(out, &component.keywords)?;
    // the order of the published catalog: provides, replaces, requires (and the other relations), screenshots, releases
    provides(out, &component.provides)?;
    for extended in &component.extends {
        out.text(&Tag::new("extends"), extended)?;
    }
    replaces(out, &component.replaces)?;
    for relation in &component.relations {
        write_relation(out, relation)?;
    }
    parts::screenshots(out, &component.screenshots)?;
    parts::releases(out, &component.releases)?;
    for rating in &component.content_ratings {
        parts::content_rating(out, rating)?;
    }
    languages(out, &component.languages)?;
    for package in &component.pkgnames {
        out.text(&Tag::new("pkgname"), package)?;
    }
    optional_text(out, "source_pkgname", component.source_pkgname.as_deref())?;
    pairs(out, "custom", &component.custom)?;
    pairs(out, "metadata", &component.metadata)?;
    for part in &component.foreign {
        parts::foreign(out, part)?;
    }
    out.end("component")
}

/// A tag with `xml:lang` when a language is given.
pub(crate) fn language_tag<'a>(name: &'a str, language: Option<&'a str>) -> Tag<'a> {
    Tag::new(name).optional("xml:lang", language)
}

/// One element per language.
pub(crate) fn translated(out: &mut Out, name: &str, texts: &Translated) -> Result<(), WriteError> {
    for (language, text) in &texts.texts {
        out.text(&language_tag(name, language.as_deref()), text)?;
    }
    Ok(())
}

fn optional_text(out: &mut Out, name: &str, value: Option<&str>) -> Result<(), WriteError> {
    match value {
        Some(value) => out.text(&Tag::new(name), value),
        None => Ok(()),
    }
}

/// `<outer><inner>value</inner>...</outer>`, nothing when there is no value.
fn list(out: &mut Out, outer: &str, inner: &str, values: &[String]) -> Result<(), WriteError> {
    if values.is_empty() {
        return Ok(());
    }
    out.start(&Tag::new(outer))?;
    for value in values {
        out.text(&Tag::new(inner), value)?;
    }
    out.end(outer)
}

fn write_developer(out: &mut Out, developer: &Developer) -> Result<(), WriteError> {
    let tag = Tag::new("developer").optional("id", developer.id.as_deref());
    if developer.name.texts.is_empty() {
        return out.empty(&tag);
    }
    out.start(&tag)?;
    translated(out, "name", &developer.name)?;
    out.end("developer")
}

fn write_launchable(out: &mut Out, launchable: &Launchable) -> Result<(), WriteError> {
    let kind = words::launchable_kind(&launchable.kind);
    out.text(
        &Tag::new("launchable").attribute("type", kind),
        &launchable.value,
    )
}

fn write_bundle(out: &mut Out, bundle: &Bundle) -> Result<(), WriteError> {
    let kind = words::bundle_kind(&bundle.kind);
    let tag = Tag::new("bundle")
        .attribute("type", kind)
        .optional("runtime", bundle.runtime.as_deref())
        .optional("sdk", bundle.sdk.as_deref())
        .others(&bundle.other_attributes);
    out.text(&tag, &bundle.value)
}

fn keywords(out: &mut Out, keywords: &[Keyword]) -> Result<(), WriteError> {
    if keywords.is_empty() {
        return Ok(());
    }
    out.start(&Tag::new("keywords"))?;
    for keyword in keywords {
        out.text(
            &language_tag("keyword", keyword.language.as_deref()),
            &keyword.value,
        )?;
    }
    out.end("keywords")
}

fn provides(out: &mut Out, provided: &[Provided]) -> Result<(), WriteError> {
    if provided.is_empty() {
        return Ok(());
    }
    out.start(&Tag::new("provides"))?;
    for item in provided {
        let name = words::provided_element(&item.kind);
        out.text(&Tag::new(name).others(&item.attributes), &item.value)?;
    }
    out.end("provides")
}

/// `<replaces><id>...</id></replaces>`, nothing when there is none. Several `<replaces>` blocks of a file are read as one list and written as ONE
/// block; a `<replaces>` block without an `<id>` is not kept. An empty id is refused. A claim to replace is catalog DATA: nothing here (nor in a
/// consumer) may act on it without the checks of the publisher of the replaced component.
fn replaces(out: &mut Out, replaced: &[Replaced]) -> Result<(), WriteError> {
    if replaced.is_empty() {
        return Ok(());
    }
    if replaced.iter().any(|row| row.id.trim().is_empty()) {
        return Err(WriteError::new("a `replaces` id is empty".to_owned()));
    }
    out.start(&Tag::new("replaces"))?;
    for row in replaced {
        let tag = Tag::new("id")
            .optional("fs-below", row.below.as_deref())
            .optional("fs-kind", row.kind.as_deref())
            .others(&row.other_attributes);
        out.text(&tag, &row.id)?;
    }
    out.end("replaces")
}

fn write_relation(out: &mut Out, relation: &Relation) -> Result<(), WriteError> {
    let block = words::relation_block(&relation.kind);
    if relation.items.is_empty() {
        return out.empty(&Tag::new(block));
    }
    out.start(&Tag::new(block))?;
    for item in &relation.items {
        let compare = item.compare.as_ref().map(words::compare);
        let tag = Tag::new(&item.item)
            .optional("version", item.version.as_deref())
            .optional("compare", compare);
        out.text(&tag, &item.value)?;
    }
    out.end(block)
}

fn languages(out: &mut Out, languages: &[Language]) -> Result<(), WriteError> {
    if languages.is_empty() {
        return Ok(());
    }
    out.start(&Tag::new("languages"))?;
    for language in languages {
        out.text(
            &Tag::new("lang").number("percentage", language.percentage),
            &language.code,
        )?;
    }
    out.end("languages")
}

/// `<block><value key="...">...</value>...</block>` (`custom`, `metadata`), nothing when there is no pair.
fn pairs(out: &mut Out, block: &str, pairs: &Custom) -> Result<(), WriteError> {
    if pairs.values.is_empty() {
        return Ok(());
    }
    out.start(&Tag::new(block))?;
    for (key, value) in &pairs.values {
        out.text(&Tag::new("value").attribute("key", key), value)?;
    }
    out.end(block)
}
