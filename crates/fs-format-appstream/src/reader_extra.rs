//! Pattern: Adapter – the parts of a component beyond the first subset (developer, categories, keywords, launchables, bundles,
//! provides, content rating, languages, structured description) and the foreign part for every element without a name here.

use roxmltree::Node;

use crate::extra::{
    Bundle, BundleKind, Developer, Keyword, Launchable, LaunchableKind, Provided, ProvidedKind,
};
use crate::extra_content::{
    ContentLevel, ContentRating, Described, DescriptionBlock, Foreign, Language,
};
use crate::reader::{XML_NS, kids, others};
use crate::text::squeeze;

/// Child elements of `<component>` that the reader names. Everything else becomes a [`Foreign`] part.
pub(crate) const KNOWN: &[&str] = &[
    "id",
    "name",
    "summary",
    "description",
    "project_license",
    "metadata_license",
    "url",
    "icon",
    "screenshots",
    "releases",
    "provides",
    "extends",
    "replaces",
    "requires",
    "recommends",
    "supports",
    "custom",
    "metadata",
    "developer",
    "developer_name",
    "categories",
    "keywords",
    "launchable",
    "bundle",
    "content_rating",
    "pkgname",
    "source_pkgname",
    "languages",
];

fn text(n: Node) -> String {
    n.text().unwrap_or_default().trim().to_owned()
}

fn language(n: Node) -> Option<String> {
    n.attribute((XML_NS, "lang")).map(str::to_owned)
}

pub(crate) fn developer(c: Node) -> Option<Developer> {
    if let Some(d) = kids(c, "developer").next() {
        let mut out = Developer::new();
        out.id = d.attribute("id").map(str::to_owned);
        for n in kids(d, "name") {
            out.name.texts.push((language(n), squeeze(n)));
        }
        return Some(out);
    }
    // The older `<developer_name>` (still written by many catalogs) is the same thing without an id.
    let legacy: Vec<_> = kids(c, "developer_name").collect();
    if legacy.is_empty() {
        return None;
    }
    let mut out = Developer::new();
    for n in legacy {
        out.name.texts.push((language(n), squeeze(n)));
    }
    Some(out)
}

pub(crate) fn categories(c: Node) -> Vec<String> {
    kids(c, "categories")
        .flat_map(|cs| kids(cs, "category"))
        .map(text)
        .filter(|t| !t.is_empty())
        .collect()
}

pub(crate) fn keywords(c: Node) -> Vec<Keyword> {
    kids(c, "keywords")
        .flat_map(|ks| kids(ks, "keyword"))
        .map(|n| Keyword::new(language(n), squeeze(n)))
        .filter(|k| !k.value.is_empty())
        .collect()
}

pub(crate) fn launchables(c: Node) -> Vec<Launchable> {
    kids(c, "launchable")
        .map(|n| {
            Launchable::new(
                LaunchableKind::from_text(n.attribute("type").unwrap_or_default()),
                text(n),
            )
        })
        .collect()
}

pub(crate) fn bundles(c: Node) -> Vec<Bundle> {
    kids(c, "bundle")
        .map(|n| {
            let mut b = Bundle::new(
                BundleKind::from_text(n.attribute("type").unwrap_or_default()),
                text(n),
            );
            b.runtime = n.attribute("runtime").map(str::to_owned);
            b.sdk = n.attribute("sdk").map(str::to_owned);
            b.other_attributes = others(n, &["type", "runtime", "sdk"]);
            b
        })
        .collect()
}

pub(crate) fn provides(c: Node) -> Vec<Provided> {
    kids(c, "provides")
        .flat_map(|p| p.children().filter(Node::is_element))
        .map(|n| {
            let mut p = Provided::new(ProvidedKind::from_element(n.tag_name().name()), text(n));
            p.attributes = n
                .attributes()
                .map(|a| (a.name().to_owned(), a.value().to_owned()))
                .collect();
            p
        })
        .collect()
}

pub(crate) fn content_ratings(c: Node) -> Vec<ContentRating> {
    kids(c, "content_rating")
        .map(|r| {
            let mut out = ContentRating::new(r.attribute("type").unwrap_or_default());
            for a in kids(r, "content_attribute") {
                out.attributes.push((
                    a.attribute("id").unwrap_or_default().to_owned(),
                    ContentLevel::from_text(&text(a)),
                ));
            }
            out
        })
        .collect()
}

pub(crate) fn languages(c: Node, warnings: &mut Vec<String>) -> Vec<Language> {
    kids(c, "languages")
        .flat_map(|ls| kids(ls, "lang"))
        .map(|n| {
            let mut l = Language::new(text(n));
            if let Some(raw) = n.attribute("percentage") {
                match raw.trim().parse() {
                    Ok(p) => l.percentage = Some(p),
                    Err(_) => warnings.push(format!("<lang> percentage is not a number: `{raw}`")),
                }
            }
            l
        })
        .collect()
}

pub(crate) fn names(c: Node, tag: &str) -> Vec<String> {
    kids(c, tag).map(text).filter(|t| !t.is_empty()).collect()
}

/// The `<description>` blocks per language. `<p>` is a paragraph, `<ul>` and `<ol>` are lists of their `<li>` texts; any other
/// block element is kept as a paragraph of its flattened text.
pub(crate) fn described(c: Node) -> Described {
    let mut out = Described::new();
    for d in kids(c, "description") {
        let mut blocks = Vec::new();
        for b in d.children().filter(Node::is_element) {
            match b.tag_name().name() {
                "ul" => blocks.push(DescriptionBlock::Unordered(items(b))),
                "ol" => blocks.push(DescriptionBlock::Ordered(items(b))),
                _ => {
                    let t = squeeze(b);
                    if !t.is_empty() {
                        blocks.push(DescriptionBlock::Paragraph(t));
                    }
                }
            }
        }
        // A description with plain text and no block element is one paragraph.
        if blocks.is_empty() {
            let t = squeeze(d);
            if !t.is_empty() {
                blocks.push(DescriptionBlock::Paragraph(t));
            }
        }
        out.texts.push((language(d), blocks));
    }
    out
}

fn items(list: Node) -> Vec<String> {
    kids(list, "li").map(squeeze).collect()
}

/// Every child element of `c` that the reader has no name for, kept whole down to `max_depth` levels.
pub(crate) fn foreign(c: Node, max_depth: u32, warnings: &mut Vec<String>) -> Vec<Foreign> {
    foreign_except(c, KNOWN, max_depth, warnings)
}

/// Every child element of `n` whose name is not in `known`, kept whole down to `max_depth` levels.
pub(crate) fn foreign_except(
    n: Node,
    known: &[&str],
    max_depth: u32,
    warnings: &mut Vec<String>,
) -> Vec<Foreign> {
    n.children()
        .filter(Node::is_element)
        .filter(|k| !known.contains(&k.tag_name().name()))
        .map(|k| keep(k, max_depth, warnings))
        .collect()
}

fn keep(n: Node, depth_left: u32, warnings: &mut Vec<String>) -> Foreign {
    let mut f = Foreign::new(n.tag_name().name());
    f.attributes = n
        .attributes()
        .map(|a| {
            let name = if a.namespace() == Some(XML_NS) {
                format!("xml:{}", a.name())
            } else {
                a.name().to_owned()
            };
            (name, a.value().to_owned())
        })
        .collect();
    f.text = n
        .children()
        .filter(Node::is_text)
        .filter_map(|t| t.text())
        .collect::<Vec<_>>()
        .join(" ")
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ");
    let kids: Vec<Node> = n.children().filter(Node::is_element).collect();
    if depth_left == 0 {
        if !kids.is_empty() {
            warnings.push(format!(
                "<{}> has children below the depth limit; they are not kept",
                f.name
            ));
        }
    } else {
        f.children = kids
            .into_iter()
            .map(|k| keep(k, depth_left - 1, warnings))
            .collect();
    }
    f
}

/// The `<replaces><id>` rows of a component, in file order. What is not kept is named in `warnings`: a child that is not `<id>`, an attribute of
/// `<replaces>`, an empty id. The attributes of an `<id>` are kept (`fs-below`, `fs-kind`, the others in `other_attributes`).
pub(crate) fn replaces(c: Node, warnings: &mut Vec<String>) -> Vec<crate::Replaced> {
    let mut rows = Vec::new();
    for block in kids(c, "replaces") {
        for child in block.children().filter(Node::is_element) {
            if child.tag_name().name() != "id" {
                warnings.push(format!(
                    "<replaces> child <{}> is not kept (only <id> is)",
                    child.tag_name().name()
                ));
            }
        }
        for attribute in block.attributes() {
            warnings.push(format!(
                "<replaces> attribute `{}` is not kept",
                attribute.name()
            ));
        }
        for n in kids(block, "id") {
            let id = n.text().unwrap_or_default().trim().to_owned();
            if id.is_empty() {
                warnings.push("<replaces> has an empty <id>: dropped".to_owned());
                continue;
            }
            let mut row = crate::Replaced::new(id);
            row.below = n.attribute("fs-below").map(str::to_owned);
            row.kind = n.attribute("fs-kind").map(str::to_owned);
            row.other_attributes = others(n, &["fs-below", "fs-kind"]);
            rows.push(row);
        }
    }
    rows
}
