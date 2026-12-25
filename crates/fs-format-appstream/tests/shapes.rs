//! IC-0b: small shapes of the reader: content rating levels, the older developer name, an unknown element kept whole.

use fs_format_appstream::{
    Collection, Compare, ContentLevel, LimitedMetainfo, Metainfo, ReadLimits, RelationKind,
};

fn read(xml: &str) -> Collection {
    LimitedMetainfo::default().read_collection(xml).unwrap()
}

#[test]
fn content_rating_levels_are_words_not_text() {
    let c = read(
        r#"<components><component><id>a</id><content_rating type="oars-1.1">
<content_attribute id="violence-cartoon">mild</content_attribute><content_attribute id="x">weird</content_attribute>
</content_rating></component></components>"#,
    );
    let r = &c.components[0].content_ratings[0];
    assert_eq!(r.scheme, "oars-1.1");
    assert_eq!(
        r.attributes[0],
        ("violence-cartoon".to_owned(), ContentLevel::Mild)
    );
    assert_eq!(r.attributes[1].1, ContentLevel::Other("weird".to_owned()));
}

#[test]
fn legacy_developer_name_is_read_as_a_developer_without_id() {
    let c = read(
        "<components><component><id>a</id><developer_name>The Team</developer_name></component></components>",
    );
    let d = c.components[0].developer.as_ref().unwrap();
    assert_eq!(
        (d.id.as_deref(), d.name.exact(None)),
        (None, Some("The Team"))
    );
}

#[test]
fn an_unknown_element_is_kept_whole_and_too_deep_children_are_named() {
    let xml = r#"<components><component><id>a</id>
<x-thing k="v" xml:lang="de">text<inner><deeper><deepest/></deeper></inner></x-thing></component></components>"#;
    let c = LimitedMetainfo::new(ReadLimits::default().with_max_foreign_depth(1))
        .read_collection(xml)
        .unwrap();
    let f = &c.components[0].foreign[0];
    assert_eq!(f.name, "x-thing");
    assert_eq!(f.text, "text");
    assert!(f.attributes.contains(&("k".to_owned(), "v".to_owned())));
    assert!(
        f.attributes
            .contains(&("xml:lang".to_owned(), "de".to_owned()))
    );
    assert_eq!(f.children[0].name, "inner");
    assert_eq!(f.children[0].children, []);
    assert!(
        c.components[0]
            .warnings
            .iter()
            .any(|w| w.contains("depth limit"))
    );
}

/// Cards of the surviving mutants: the kind of a relation block (`supports` is not `requires`), the comparison, and the kind, width and
/// height of a screenshot image.
#[test]
fn supports_and_image_fields_are_kept_as_written() {
    let c = LimitedMetainfo::default()
        .read_component(
            r#"<component><id>a</id>
<requires><id version="1.2" compare="ge">org.x</id></requires>
<supports><control>pointing</control><id>org.y</id></supports>
<screenshots><screenshot><image type="thumbnail" width="224" height="126">http://t</image>
<image type="source">http://s</image></screenshot></screenshots></component>"#,
        )
        .unwrap();
    let kinds: Vec<_> = c.relations.iter().map(|r| &r.kind).collect();
    assert_eq!(kinds, [&RelationKind::Requires, &RelationKind::Supports]);
    assert_eq!(c.relations[1].items.len(), 2);
    assert_eq!(c.relations[1].items[0].item, "control");
    assert_eq!(c.relations[0].items[0].compare, Some(Compare::Ge));
    let images = &c.screenshots[0].images;
    assert_eq!(images[0].kind.as_deref(), Some("thumbnail"));
    assert_eq!((images[0].width, images[0].height), (Some(224), Some(126)));
    assert_eq!(images[1].kind.as_deref(), Some("source"));
    assert_eq!((images[1].width, images[1].height), (None, None));
}
