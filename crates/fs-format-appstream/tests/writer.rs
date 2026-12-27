//! The writer: byte-stable, round trip, fixpoint, accepted by the bounded reader; on hand-built values and on the real catalogs.

mod common;

use fs_format_appstream::{
    Collection, Component, ComponentKind, LimitedMetainfo, Metainfo, write_collection,
    write_component,
};

const CATALOGS: [&str; 3] = [
    include_str!("data/catalog-excerpt.xml"),
    include_str!("data/flathub-3.xml"),
    include_str!("data/fedora-3.xml"),
];

fn read(xml: &str) -> Collection {
    LimitedMetainfo::default().read_collection(xml).unwrap()
}

#[test]
fn writing_twice_gives_the_same_bytes() {
    let collection = common::collection();
    let first = write_collection(&collection).unwrap();
    assert_eq!(first, write_collection(&collection.clone()).unwrap());
    let component = common::rich();
    assert_eq!(
        write_component(&component).unwrap(),
        write_component(&component).unwrap()
    );
}

#[test]
fn reading_the_written_text_gives_the_data_back() {
    let collection = common::collection();
    let written = write_collection(&collection).unwrap();
    assert_eq!(read(&written), collection);
    let component = common::rich();
    let single = write_component(&component).unwrap();
    assert_eq!(
        LimitedMetainfo::default().read_component(&single).unwrap(),
        component
    );
}

#[test]
fn writing_what_was_read_from_the_written_text_is_a_fixpoint() {
    let written = write_collection(&common::collection()).unwrap();
    assert_eq!(write_collection(&read(&written)).unwrap(), written);
    let single = write_component(&common::rich()).unwrap();
    let again = LimitedMetainfo::default().read_component(&single).unwrap();
    assert_eq!(write_component(&again).unwrap(), single);
}

#[test]
fn the_bounded_reader_with_default_limits_accepts_the_written_text() {
    let written = write_collection(&common::collection()).unwrap();
    let read_back = LimitedMetainfo::default()
        .read_collection(&written)
        .unwrap();
    assert_eq!(read_back.errors, []);
    assert!(read_back.components.iter().all(|c| c.warnings.is_empty()));
}

#[test]
fn the_real_catalogs_round_trip_and_reach_a_fixpoint() {
    for xml in CATALOGS {
        let collection = read(xml);
        assert_eq!(collection.errors, []);
        let written = write_collection(&collection).unwrap();
        // Warnings included: what made the reader warn is written back and makes it warn the same way.
        assert_eq!(read(&written), collection);
        assert_eq!(write_collection(&read(&written)).unwrap(), written);
        for component in &collection.components {
            let single = write_component(component).unwrap();
            assert_eq!(
                &LimitedMetainfo::default().read_component(&single).unwrap(),
                component
            );
        }
    }
}

#[test]
fn the_layout_is_fixed() {
    let mut collection = Collection::new();
    collection.origin = Some("example".into());
    collection.fs_serial = Some(7);
    let mut component = Component::new("org.example.A", ComponentKind::Addon);
    component.name.texts.push((None, "A & B".into()));
    component
        .custom
        .values
        .push(("fs:kind".into(), "module".into()));
    component
        .custom
        .values
        .push(("fs:empty".into(), String::new()));
    collection.components.push(component);
    let expected = "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n\
<components origin=\"example\" fs-serial=\"7\">\n  <component type=\"addon\">\n    <id>org.example.A</id>\n    \
<name>A &amp; B</name>\n    <custom>\n      <value key=\"fs:kind\">module</value>\n      <value key=\"fs:empty\"/>\n    \
</custom>\n  </component>\n</components>\n";
    assert_eq!(write_collection(&collection).unwrap(), expected);
    assert_eq!(
        write_collection(&Collection::new()).unwrap(),
        "<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n<components/>\n"
    );
}

#[test]
fn a_reader_warning_is_not_data_and_what_caused_it_is_written_back() {
    let xml = r#"<components><component><id>a</id><icon type="stock" width="big">x</icon>
        <releases><release date="2026-01-01"/></releases></component></components>"#;
    let collection = read(xml);
    assert_eq!(collection.components[0].warnings.len(), 2);
    let written = write_collection(&collection).unwrap();
    assert_eq!(read(&written), collection);
    // A held warning that the text does not cause is not written and not refused: warnings describe a reading.
    let mut component = common::rich();
    component.warnings.push("from an earlier reading".into());
    let single = write_component(&component).unwrap();
    assert_eq!(single, write_component(&common::rich()).unwrap());
}

/// The element order of the published catalog: `provides`, `replaces`, `requires`, `screenshots`, `releases`, `custom`; `replaces` is a typed list and
/// reads back.
#[test]
fn the_elements_come_in_the_order_of_the_published_catalog() {
    let written = write_component(&common::rich()).unwrap();
    let place = |tag: &str| {
        written
            .find(&format!("<{tag}>"))
            .or_else(|| written.find(&format!("<{tag} ")))
            .unwrap_or_else(|| panic!("no <{tag}> in {written}"))
    };
    let order = [
        "provides",
        "replaces",
        "requires",
        "screenshots",
        "releases",
        "custom",
    ];
    for pair in order.windows(2) {
        assert!(
            place(pair[0]) < place(pair[1]),
            "<{}> must come before <{}>",
            pair[0],
            pair[1]
        );
    }
    assert!(written.contains("<replaces>"));
    assert!(written.contains(r#"<id fs-below="2.0" fs-kind="app">org.example.Old</id>"#));
    let read = LimitedMetainfo::default().read_component(&written).unwrap();
    assert_eq!(read.replaces, common::rich().replaces);
    assert_eq!(read.replaces[0].below.as_deref(), Some("2.0"));
    assert_eq!(read.replaces[0].kind.as_deref(), Some("app"));
    assert!(read.foreign.iter().all(|part| part.name != "replaces"));
}

/// An empty `replaces` id is refused by the writer, never written as an empty element.
#[test]
fn an_empty_replaces_id_is_refused() {
    let mut component = common::rich();
    component.replaces = vec![fs_format_appstream::Replaced::new(String::new())];
    assert!(write_component(&component).is_err());
}

/// An empty `<id>` inside `<replaces>` is dropped on read with a warning, so what is read can always be written.
#[test]
fn an_empty_replaces_id_in_a_file_is_dropped_with_a_warning() {
    let xml = "<component type=\"addon\"><id>org.example.A</id><name>A</name><summary>a</summary><replaces><id>  </id><id>org.example.Old</id></replaces></component>";
    let read = LimitedMetainfo::default().read_component(xml).unwrap();
    assert_eq!(read.replaces.len(), 1);
    assert_eq!(read.replaces[0].id, "org.example.Old");
    assert!(read.warnings.iter().any(|w| w.contains("empty <id>")));
    assert!(write_component(&read).is_ok());
}

/// What the typed `replaces` does not hold is named, never dropped silently: a child that is not `<id>` and an attribute of `<replaces>` give a warning;
/// an attribute of an `<id>` is kept in `other_attributes`.
#[test]
fn what_replaces_does_not_keep_is_named_in_a_warning() {
    let xml = "<component type=\"addon\"><id>org.example.A</id><name>A</name><summary>a</summary><replaces note=\"x\"><other>y</other><id note=\"z\">org.example.Old</id></replaces></component>";
    let read = LimitedMetainfo::default().read_component(xml).unwrap();
    assert_eq!(read.replaces.len(), 1);
    assert_eq!(
        read.replaces[0].other_attributes,
        [("note".to_owned(), "z".to_owned())]
    );
    let said = |part: &str| read.warnings.iter().any(|w| w.contains(part));
    assert!(said("child <other>"), "{:?}", read.warnings);
    assert!(said("attribute `note`"), "{:?}", read.warnings);
}
