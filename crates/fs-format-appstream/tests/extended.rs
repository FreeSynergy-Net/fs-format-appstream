//! IC-0b: the reader delivers everything `AppStream` carries, on two real catalogs (Flathub and Fedora).

use fs_format_appstream::{
    BundleKind, Collection, DescriptionBlock, LaunchableKind, LimitedMetainfo, Metainfo,
    ProvidedKind,
};

const FLATHUB: &str = include_str!("data/flathub-3.xml");
const FEDORA: &str = include_str!("data/fedora-3.xml");

fn read(xml: &str) -> Collection {
    LimitedMetainfo::default().read_collection(xml).unwrap()
}

/// Every element name that appears below a `<component>` in the text.
fn element_names(xml: &str) -> Vec<String> {
    let doc = roxmltree::Document::parse(xml).unwrap();
    let mut names: Vec<String> = doc
        .descendants()
        .filter(|n| {
            n.is_element()
                && n.ancestors().any(|a| a.has_tag_name("component"))
                && !n.has_tag_name("component")
        })
        .map(|n| n.tag_name().name().to_owned())
        .collect();
    names.sort();
    names.dedup();
    names
}

fn foreign_names(c: &Collection) -> Vec<String> {
    fn walk(f: &fs_format_appstream::Foreign, out: &mut Vec<String>) {
        out.push(f.name.clone());
        for k in &f.children {
            walk(k, out);
        }
    }
    let mut out = Vec::new();
    for comp in &c.components {
        for f in &comp.foreign {
            walk(f, &mut out);
        }
        for r in &comp.releases {
            for f in &r.foreign {
                walk(f, &mut out);
            }
            for a in &r.artifacts {
                for f in &a.foreign {
                    walk(f, &mut out);
                }
            }
        }
        for s in &comp.screenshots {
            for f in &s.foreign {
                walk(f, &mut out);
            }
        }
    }
    out
}

/// Elements the reader names with a typed field (below `<component>`, any depth); all others must arrive in a `foreign` part.
const TYPED: &[&str] = &[
    "id",
    "name",
    "summary",
    "description",
    "p",
    "ul",
    "ol",
    "li",
    "em",
    "code",
    "project_license",
    "metadata_license",
    "url",
    "icon",
    "screenshots",
    "screenshot",
    "image",
    "caption",
    "releases",
    "release",
    "artifacts",
    "artifact",
    "location",
    "checksum",
    "size",
    "provides",
    "mediatype",
    "extends",
    "requires",
    "recommends",
    "supports",
    "custom",
    "metadata",
    "value",
    "developer",
    "developer_name",
    "categories",
    "category",
    "keywords",
    "keyword",
    "launchable",
    "bundle",
    "content_rating",
    "content_attribute",
    "pkgname",
    "source_pkgname",
    "languages",
    "lang",
    "binary",
    "library",
    "dbus",
    "firmware",
    "font",
    "modalias",
    "codec",
];

#[test]
fn no_element_of_the_two_real_catalogs_is_lost() {
    for xml in [FLATHUB, FEDORA] {
        let c = read(xml);
        assert_eq!(c.errors, []);
        let foreign = foreign_names(&c);
        for name in element_names(xml) {
            // Relation entries (children of requires/recommends/supports) are typed too; they carry their element name.
            let relation_item = c
                .components
                .iter()
                .flat_map(|x| &x.relations)
                .any(|r| r.items.iter().any(|i| i.item == name));
            assert!(
                TYPED.contains(&name.as_str()) || foreign.contains(&name) || relation_item,
                "element <{name}> is neither typed nor kept as foreign"
            );
        }
    }
}

#[test]
fn counts_of_the_typed_values_equal_the_counts_in_the_text() {
    for xml in [FLATHUB, FEDORA] {
        let c = read(xml);
        let sum = |f: fn(&fs_format_appstream::Component) -> usize| {
            c.components.iter().map(f).sum::<usize>()
        };
        assert_eq!(
            sum(|x| x.categories.len()),
            xml.matches("<category>").count()
        );
        assert_eq!(
            sum(|x| x.keywords.len()),
            xml.matches("<keyword").count() - xml.matches("<keywords").count()
        );
        assert_eq!(
            sum(|x| x.launchables.len()),
            xml.matches("<launchable").count()
        );
        assert_eq!(sum(|x| x.bundles.len()), xml.matches("<bundle").count());
        assert_eq!(sum(|x| x.icons.len()), xml.matches("<icon").count());
        assert_eq!(
            sum(|x| x.screenshots.len()),
            xml.matches("<screenshot ").count() + xml.matches("<screenshot>").count()
        );
        let images: usize = c
            .components
            .iter()
            .flat_map(|x| &x.screenshots)
            .map(|s| s.images.len())
            .sum();
        assert_eq!(images, xml.matches("<image").count());
        assert_eq!(
            sum(|x| x.content_ratings.len()),
            xml.matches("<content_rating").count()
        );
        let attrs: usize = c
            .components
            .iter()
            .flat_map(|x| &x.content_ratings)
            .map(|r| r.attributes.len())
            .sum();
        assert_eq!(attrs, xml.matches("<content_attribute").count());
        assert_eq!(sum(|x| x.pkgnames.len()), xml.matches("<pkgname>").count());
        assert_eq!(
            sum(|x| x.languages.len()),
            xml.matches("<lang").count() - xml.matches("<languages").count()
        );
    }
}

#[test]
fn flathub_component_carries_developer_launchable_bundle_and_rating() {
    let c = read(FLATHUB);
    let lm = c
        .components
        .iter()
        .find(|x| x.id == "ai.lmstudio.lm-studio")
        .unwrap();
    let dev = lm.developer.as_ref().unwrap();
    assert_eq!(dev.id.as_deref(), Some("ai.lmstudio"));
    assert_eq!(dev.name.exact(None), Some("Element Labs, Inc."));
    assert_eq!(lm.categories, ["Utility", "Development", "Chat"]);
    assert_eq!(lm.launchables[0].kind, LaunchableKind::DesktopId);
    assert_eq!(lm.launchables[0].value, "ai.lmstudio.lm-studio.desktop");
    assert!(
        lm.provides
            .iter()
            .any(|p| p.kind == ProvidedKind::MediaType && p.value == "x-scheme-handler/lmstudio")
    );
    assert_eq!(lm.media_types, ["x-scheme-handler/lmstudio"]);
    // The icon of every type arrives, with its size.
    let kinds: Vec<_> = lm.icons.iter().map(|i| i.kind.as_str()).collect();
    assert_eq!(kinds, ["cached", "remote", "cached", "stock"]);
    assert_eq!(lm.icons[1].width, Some(128));
    // The screenshot has a source and thumbnails with their sizes.
    let shot = &lm.screenshots[0];
    assert!(shot.default);
    assert_eq!(shot.images[0].kind.as_deref(), Some("source"));
    assert_eq!(
        shot.images
            .iter()
            .filter(|i| i.kind.as_deref() == Some("thumbnail"))
            .count(),
        4
    );
    assert_eq!(shot.caption.exact(None), Some("Main window"));
    // Bundles of the other two apps are flatpak.
    assert!(
        c.components
            .iter()
            .any(|x| x.bundles.iter().any(|b| b.kind == BundleKind::Flatpak))
    );
    assert!(c.components.iter().all(|x| !x.content_ratings.is_empty()));
}

#[test]
fn the_description_comes_as_paragraphs_and_lists() {
    let c = read(FLATHUB);
    let lm = c
        .components
        .iter()
        .find(|x| x.id == "ai.lmstudio.lm-studio")
        .unwrap();
    let blocks = lm.description_blocks.exact(None).unwrap();
    assert!(
        matches!(&blocks[0], DescriptionBlock::Paragraph(p) if p.starts_with("LM Studio is a desktop app"))
    );
    let DescriptionBlock::Unordered(items) = &blocks[2] else {
        panic!("expected a list, got {:?}", blocks[2])
    };
    assert_eq!(items.len(), 14);
    // A line break inside an item is squeezed to one blank.
    assert!(items[0].contains("without cloud dependency"));
}

#[test]
fn fedora_shapes_are_read_and_kept() {
    let c = read(FEDORA);
    let atomorun = c
        .components
        .iter()
        .find(|x| x.id == "atomorun.desktop")
        .unwrap();
    assert_ne!(atomorun.pkgnames.len(), 0);
    assert!(c.components.iter().any(|x| x.source_pkgname.is_some()));
    assert_ne!(atomorun.categories.len(), 0);
    let names = foreign_names(&c);
    assert!(
        names.iter().any(|n| n == "kudos"),
        "<kudos> must be kept as a foreign part"
    );
    assert!(c.components.iter().any(|x| !x.languages.is_empty()));
}
