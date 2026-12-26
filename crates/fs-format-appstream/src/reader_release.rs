//! Pattern: Adapter – the parts of a component that carry files and pictures (releases, artifacts, icons, screenshots).
//! Nothing here fails a component: what cannot be read is left empty, kept as text where the type allows, and named in `warnings`.

use roxmltree::Node;

use crate::reader::{kids, number, others, translated};
use crate::{Artifact, Checksum, Icon, Image, Release, Screenshot, Size};

pub(crate) fn releases(c: Node, max_depth: u32, warnings: &mut Vec<String>) -> Vec<Release> {
    let mut all = Vec::new();
    for (index, r) in kids(c, "releases")
        .flat_map(|rs| kids(rs, "release"))
        .enumerate()
    {
        let mut out = Release::new(r.attribute("version").map(str::to_owned));
        if out.version.is_none() {
            warnings.push(format!("release number {index} has no version"));
        }
        out.kind = r.attribute("type").map(str::to_owned);
        out.date = r.attribute("date").map(str::to_owned);
        out.timestamp = r.attribute("timestamp").map(str::to_owned);
        out.description = translated(r, "description", true);
        out.other_attributes = others(r, &["version", "type", "date", "timestamp"]);
        out.foreign = foreign_children(r, &["description", "artifacts"], max_depth, warnings);
        out.artifacts = kids(r, "artifacts")
            .flat_map(|a| kids(a, "artifact"))
            .map(|a| artifact(a, max_depth, warnings))
            .collect();
        all.push(out);
    }
    all
}

fn artifact(a: Node, max_depth: u32, warnings: &mut Vec<String>) -> Artifact {
    let mut out = Artifact::new();
    out.kind = a.attribute("type").map(str::to_owned);
    out.platform = a.attribute("platform").map(str::to_owned);
    out.fs_format = a.attribute("fs-format").map(str::to_owned);
    out.fs_signature = a.attribute("fs-signature").map(str::to_owned);
    out.other_attributes = others(a, &["type", "platform", "fs-format", "fs-signature"]);
    out.locations = kids(a, "location")
        .filter_map(|n| n.text())
        .map(|t| t.trim().to_owned())
        .collect();
    out.checksums = kids(a, "checksum")
        .map(|n| {
            Checksum::new(
                n.attribute("type").unwrap_or_default(),
                // As written: a hash with a space or a line break around it reaches the consumer's check unchanged.
                n.text().unwrap_or_default(),
            )
        })
        .collect();
    for n in kids(a, "size") {
        let size = Size::from_text(
            n.attribute("type").unwrap_or_default(),
            n.text().unwrap_or_default(),
        );
        if size.bytes.is_none() {
            warnings.push(format!("<size> is not a number: `{}`", size.text));
        }
        out.sizes.push(size);
    }
    out.foreign = foreign_children(a, &["location", "checksum", "size"], max_depth, warnings);
    out
}

pub(crate) fn icons(c: Node, warnings: &mut Vec<String>) -> Vec<Icon> {
    kids(c, "icon")
        .map(|n| {
            let mut i = Icon::new(
                n.attribute("type").unwrap_or_default(),
                n.text().unwrap_or_default().trim(),
            );
            i.other_attributes = others(n, &["type", "width", "height", "scale", "fs-sha256"]);
            i.scale = number(n, "scale", &mut i.other_attributes, warnings);
            i.width = number(n, "width", &mut i.other_attributes, warnings);
            i.height = number(n, "height", &mut i.other_attributes, warnings);
            i.fs_sha256 = n.attribute("fs-sha256").map(str::to_owned);
            i
        })
        .collect()
}

pub(crate) fn screenshots(c: Node, max_depth: u32, warnings: &mut Vec<String>) -> Vec<Screenshot> {
    kids(c, "screenshots")
        .flat_map(|ss| kids(ss, "screenshot"))
        .map(|s| {
            let mut out = Screenshot::new();
            out.default = s.attribute("type") == Some("default");
            out.caption = translated(s, "caption", false);
            out.other_attributes = others(s, &["type"]);
            out.foreign = foreign_children(s, &["image", "caption"], max_depth, warnings);
            for n in kids(s, "image") {
                let mut i = Image::new(n.text().unwrap_or_default().trim());
                i.kind = n.attribute("type").map(str::to_owned);
                i.other_attributes = others(
                    n,
                    &[
                        "type",
                        "width",
                        "height",
                        "fs-sha256",
                        "fs-license",
                        "fs-source",
                    ],
                );
                i.width = number(n, "width", &mut i.other_attributes, warnings);
                i.height = number(n, "height", &mut i.other_attributes, warnings);
                i.fs_sha256 = n.attribute("fs-sha256").map(str::to_owned);
                i.fs_license = n.attribute("fs-license").map(str::to_owned);
                i.fs_source = n.attribute("fs-source").map(str::to_owned);
                out.images.push(i);
            }
            out
        })
        .collect()
}

/// The child elements of `n` whose name is not in `known`, kept whole.
fn foreign_children(
    n: Node,
    known: &[&str],
    max_depth: u32,
    warnings: &mut Vec<String>,
) -> Vec<crate::Foreign> {
    crate::reader_extra::foreign_except(n, known, max_depth, warnings)
}
