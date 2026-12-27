//! Pattern: Adapter – the `roxmltree` reader behind the port [`Metainfo`]: one collection or one component of `AppStream` XML
//! into the typed view. Moved from `fs-packages-catalog` (format level only; the mapping to package offers stays there).
//! Exchanging this reader for the crate `appstream` later is only an exchange of this adapter.

use std::str::FromStr;

use roxmltree::{Document, Node, ParsingOptions};

#[cfg(feature = "unlimited")]
use crate::Metainfo;
use crate::{
    Collection, Compare, Component, ComponentError, ComponentKind, Custom, ReadError, ReadLimits,
    Relation, RelationItem, RelationKind, Translated, Url, reader_extra as extra,
    reader_release as parts, text::squeeze,
};

pub(crate) const XML_NS: &str = "http://www.w3.org/XML/1998/namespace";

/// Reads `AppStream` XML with `roxmltree`. Keeps no state and sets NO byte or node limit ([`ReadLimits::unlimited`]): it is the reader of text
/// that is already bounded or is ours, and its name says so. For data from outside use [`crate::LimitedMetainfo`] (its default keeps the
/// limits for foreign data).
///
/// Exists only behind the Cargo feature `unlimited` (off by default): text that was fetched or came from a person never gets here
/// by accident, a consumer has to switch the feature on in its own manifest.
#[cfg(feature = "unlimited")]
#[derive(Debug, Clone, Copy, Default)]
pub struct UnlimitedMetainfo;

#[cfg(feature = "unlimited")]
impl Metainfo for UnlimitedMetainfo {
    fn read_collection(&self, xml: &str) -> Result<Collection, ReadError> {
        read_collection(xml, &ReadLimits::unlimited())
    }

    fn read_component(&self, xml: &str) -> Result<Component, ReadError> {
        read_component(xml, &ReadLimits::unlimited())
    }
}

/// Parses with the limits: too many bytes are refused before parsing; too many nodes stop the parser; a DOCTYPE is refused.
/// A whole number written with digits only: no sign (`+5`), no space, no separator.
fn digits_only(text: &str) -> Option<u64> {
    if text.is_empty() || !text.bytes().all(|b| b.is_ascii_digit()) {
        return None;
    }
    text.parse().ok()
}

fn parse<'a>(xml: &'a str, limits: &ReadLimits) -> Result<Document<'a>, ReadError> {
    if let Some(max) = limits.max_bytes
        && xml.len() > max
    {
        return Err(ReadError::new(format!(
            "the text has {} bytes, more than the limit of {max}",
            xml.len()
        )));
    }
    let options = ParsingOptions {
        allow_dtd: false,
        nodes_limit: limits.max_nodes.unwrap_or(u32::MAX),
        ..ParsingOptions::default()
    };
    Document::parse_with_options(xml, options).map_err(|e| ReadError::new(e.to_string()))
}

pub(crate) fn read_collection(xml: &str, limits: &ReadLimits) -> Result<Collection, ReadError> {
    let doc = parse(xml, limits)?;
    let root = doc.root_element();
    if root.tag_name().name() != "components" {
        return Err(ReadError::new("root element is not <components>"));
    }
    let mut out = Collection::new();
    for a in root.attributes() {
        let (name, value) = (a.name(), a.value());
        match name {
            "version" => out.version = Some(value.to_owned()),
            "origin" => out.origin = Some(value.to_owned()),
            // A number that cannot be read is kept as written, never turned into "absent".
            "fs-serial" if digits_only(value).is_some() => out.fs_serial = digits_only(value),
            "fs-expires" if digits_only(value).is_some() => out.fs_expires = digits_only(value),
            _ => out
                .other_attributes
                .push((name.to_owned(), value.to_owned())),
        }
    }
    for (index, c) in root
        .children()
        .filter(|n| n.has_tag_name("component"))
        .enumerate()
    {
        match component(c, limits) {
            Ok(done) => out.components.push(done),
            Err(why) => out.errors.push(ComponentError::new(index, id_of(c), why)),
        }
    }
    Ok(out)
}

pub(crate) fn read_component(xml: &str, limits: &ReadLimits) -> Result<Component, ReadError> {
    let doc = parse(xml, limits)?;
    let root = doc.root_element();
    if root.tag_name().name() != "component" {
        return Err(ReadError::new("root element is not <component>"));
    }
    component(root, limits).map_err(ReadError::new)
}

/// `<id>` of a component, trimmed; `None` when missing or empty.
fn id_of(c: Node) -> Option<String> {
    c.children()
        .find(|n| n.has_tag_name("id"))
        .and_then(|n| n.text())
        .map(str::trim)
        .filter(|t| !t.is_empty())
        .map(str::to_owned)
}

/// The children of `parent` called `tag`.
pub(crate) fn kids<'a>(parent: Node<'a, 'a>, tag: &'a str) -> impl Iterator<Item = Node<'a, 'a>> {
    parent.children().filter(move |n| n.has_tag_name(tag))
}

/// The trimmed text of the first child `tag`.
fn child_text(parent: Node, tag: &str) -> Option<String> {
    kids(parent, tag)
        .next()
        .and_then(|n| n.text())
        .map(|t| t.trim().to_owned())
}

/// Texts of every child `tag` with their `xml:lang`; `markup` keeps the inner XML (for `<description>`), else tags are dropped.
pub(crate) fn translated(parent: Node, tag: &str, markup: bool) -> Translated {
    let mut out = Translated::new();
    for n in kids(parent, tag) {
        let lang = n.attribute((XML_NS, "lang")).map(str::to_owned);
        let text = if markup { inner_xml(n) } else { squeeze(n) };
        out.texts.push((lang, text));
    }
    out
}

/// The XML between the start and the end tag of `n`, as written.
fn inner_xml(n: Node) -> String {
    match (n.first_child(), n.last_child()) {
        (Some(first), Some(last)) => n.document().input_text()
            [first.range().start..last.range().end]
            .trim()
            .to_owned(),
        _ => String::new(),
    }
}

/// A number in an attribute; absent is `None`. Present but not a number: `None`, the text goes to `other` (kept as written) and a warning is made.
pub(crate) fn number<T: FromStr>(
    n: Node,
    attr: &str,
    other: &mut Vec<(String, String)>,
    warnings: &mut Vec<String>,
) -> Option<T> {
    let raw = n.attribute(attr)?;
    if let Ok(v) = raw.trim().parse() {
        return Some(v);
    }
    other.push((attr.to_owned(), raw.to_owned()));
    warnings.push(format!(
        "<{}> attribute `{attr}` is not a number: `{raw}`",
        n.tag_name().name()
    ));
    None
}

/// The attributes of `n` that are not in `known`, as written.
pub(crate) fn others(n: Node, known: &[&str]) -> Vec<(String, String)> {
    n.attributes()
        .filter(|a| !known.contains(&a.name()))
        .map(|a| (a.name().to_owned(), a.value().to_owned()))
        .collect()
}

fn component(c: Node, limits: &ReadLimits) -> Result<Component, String> {
    let id = id_of(c).ok_or("component has no <id>")?;
    let kind = c
        .attribute("type")
        .map_or(ComponentKind::Generic, ComponentKind::from_text);
    let mut out = Component::new(id, kind);
    out.name = translated(c, "name", false);
    out.summary = translated(c, "summary", false);
    out.description = translated(c, "description", true);
    out.project_license = child_text(c, "project_license");
    out.urls = kids(c, "url")
        .map(|n| {
            Url::new(
                n.attribute("type").unwrap_or_default(),
                n.text().unwrap_or_default().trim(),
            )
        })
        .collect();
    out.icons = parts::icons(c, &mut out.warnings);
    out.screenshots = parts::screenshots(c, limits.max_foreign_depth, &mut out.warnings);
    out.releases = parts::releases(c, limits.max_foreign_depth, &mut out.warnings);
    out.media_types = kids(c, "provides")
        .flat_map(|p| kids(p, "mediatype"))
        .filter_map(|n| n.text())
        .map(|t| t.trim().to_owned())
        .collect();
    out.extends = kids(c, "extends")
        .filter_map(|n| n.text())
        .map(|t| t.trim().to_owned())
        .collect();
    out.replaces = kids(c, "replaces")
        .flat_map(|block| kids(block, "id"))
        .filter_map(|n| {
            let id = n.text().unwrap_or_default().trim().to_owned();
            if id.is_empty() {
                out.warnings
                    .push("<replaces> has an empty <id>: dropped".to_owned());
                return None;
            }
            let mut row = crate::Replaced::new(id);
            row.below = n.attribute("fs-below").map(str::to_owned);
            row.kind = n.attribute("fs-kind").map(str::to_owned);
            row.other_attributes = others(n, &["fs-below", "fs-kind"]);
            Some(row)
        })
        .collect();
    out.relations = relations(c);
    out.custom = custom(c, &mut out.warnings);
    out.developer = extra::developer(c);
    out.metadata_license = child_text(c, "metadata_license");
    out.categories = extra::categories(c);
    out.keywords = extra::keywords(c);
    out.launchables = extra::launchables(c);
    out.bundles = extra::bundles(c);
    out.provides = extra::provides(c);
    out.content_ratings = extra::content_ratings(c);
    out.languages = extra::languages(c, &mut out.warnings);
    out.pkgnames = extra::names(c, "pkgname");
    out.source_pkgname = child_text(c, "source_pkgname").filter(|t| !t.is_empty());
    out.description_blocks = extra::described(c);
    out.metadata = metadata(c, &mut out.warnings);
    out.foreign = extra::foreign(c, limits.max_foreign_depth, &mut out.warnings);
    Ok(out)
}

/// `<custom><value key="...">`: every pair in file order, a key may repeat. A `<value>` without `key` is skipped and named in `warnings`.
fn custom(c: Node, warnings: &mut Vec<String>) -> Custom {
    pairs(c, "custom", warnings)
}

/// `<metadata><value key="...">`, read like `<custom>`.
fn metadata(c: Node, warnings: &mut Vec<String>) -> Custom {
    pairs(c, "metadata", warnings)
}

fn pairs(c: Node, block: &str, warnings: &mut Vec<String>) -> Custom {
    let mut out = Custom::new();
    for v in kids(c, block).flat_map(|cu| kids(cu, "value")) {
        match v.attribute("key") {
            Some(key) => out.values.push((
                key.to_owned(),
                v.text().unwrap_or_default().trim().to_owned(),
            )),
            None => warnings.push(format!(
                "a <value> in <{block}> has no key (skipped): `{}`",
                v.text().unwrap_or_default().trim()
            )),
        }
    }
    out
}

fn relations(c: Node) -> Vec<Relation> {
    [
        ("requires", RelationKind::Requires),
        ("recommends", RelationKind::Recommends),
        ("supports", RelationKind::Supports),
    ]
    .into_iter()
    .flat_map(|(tag, kind)| {
        kids(c, tag).map(move |block| {
            let mut r = Relation::new(kind.clone());
            r.items = block
                .children()
                .filter(Node::is_element)
                .map(|n| {
                    let mut item =
                        RelationItem::new(n.tag_name().name(), n.text().unwrap_or_default().trim());
                    item.version = n.attribute("version").map(str::to_owned);
                    item.compare = n.attribute("compare").map(Compare::from_text);
                    item
                })
                .collect();
            r
        })
    })
    .collect()
}
