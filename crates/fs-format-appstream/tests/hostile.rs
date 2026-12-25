//! IC-0b: hostile input is refused or bounded, never swallowed; the limits are data.

use fs_format_appstream::{LimitedMetainfo, Metainfo, ReadLimits};

#[test]
fn a_hostile_text_is_refused_not_swallowed() {
    // A DOCTYPE (entity attacks, external entities) is always refused.
    let bomb = r#"<?xml version="1.0"?><!DOCTYPE lolz [<!ENTITY lol "lol"><!ENTITY lol2 "&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;&lol;">]><components><component><id>&lol2;</id></component></components>"#;
    assert!(LimitedMetainfo::default().read_collection(bomb).is_err());
    let external = r#"<?xml version="1.0"?><!DOCTYPE c [<!ENTITY x SYSTEM "file:///etc/passwd">]><components><component><id>&x;</id></component></components>"#;
    assert!(
        LimitedMetainfo::default()
            .read_collection(external)
            .is_err()
    );
    let strict = LimitedMetainfo::new(ReadLimits::untrusted());
    assert!(strict.read_collection(bomb).is_err());
    assert!(strict.read_collection(external).is_err());
}

#[test]
fn the_byte_and_node_limits_are_data_and_refuse_over_size_text() {
    let big = format!(
        "<components><component><id>a</id><summary>{}</summary></component></components>",
        "x".repeat(10_000)
    );
    let small = LimitedMetainfo::new(ReadLimits::untrusted().with_max_bytes(1_000).unwrap());
    let err = small.read_collection(&big).unwrap_err();
    assert!(err.message.contains("limit"), "{err}");
    // The same text is read when the limit allows it.
    assert!(
        LimitedMetainfo::new(ReadLimits::untrusted())
            .read_collection(&big)
            .is_ok()
    );
    // Too many nodes stop the parser.
    let many = format!(
        "<components>{}</components>",
        "<component><id>a</id></component>".repeat(1_000)
    );
    let few = LimitedMetainfo::new(ReadLimits::untrusted().with_max_nodes(100).unwrap());
    assert!(few.read_collection(&many).is_err());
}

#[test]
fn very_deep_nesting_does_not_crash_the_reader() {
    let deep = format!(
        "<components><component><id>a</id><x>{}{}</x></component></components>",
        "<d>".repeat(5_000),
        "</d>".repeat(5_000)
    );
    // roxmltree stops the nesting itself; the answer is an error or a bounded foreign part, never a stack overflow.
    let result = LimitedMetainfo::new(ReadLimits::untrusted()).read_collection(&deep);
    if let Ok(c) = result {
        assert_eq!(c.components.len(), 1);
    }
}

/// The reader answers every cut of a real file: an error or a result, never a panic (the answer itself is not the point here).
#[test]
fn every_truncation_of_a_real_catalog_is_answered_without_a_panic() {
    let strict = LimitedMetainfo::new(ReadLimits::untrusted());
    for file in [
        include_str!("data/catalog-excerpt.xml"),
        include_str!("data/fedora-3.xml"),
        include_str!("data/flathub-3.xml"),
    ] {
        // Every char boundary of the first 4,000 bytes, then every 97th of the rest (bounded: the cost stays small).
        let mut cuts: Vec<usize> = file
            .char_indices()
            .map(|(i, _)| i)
            .filter(|i| *i < 4_000 || i % 97 == 0)
            .collect();
        cuts.push(file.len());
        for cut in cuts {
            let part = &file[..cut];
            let _ = strict.read_collection(part);
            let _ = LimitedMetainfo::default().read_collection(part);
        }
    }
}

#[test]
fn nesting_garbage_and_odd_names_are_answered_without_a_panic() {
    let strict = LimitedMetainfo::new(ReadLimits::untrusted());
    let deep = format!(
        "<components><component><id>a</id>{}x{}</component></components>",
        "<e>".repeat(5_000),
        "</e>".repeat(5_000)
    );
    let long_attr = format!(
        "<components version=\"{}\"><component><id>a</id></component></components>",
        "9".repeat(100_000)
    );
    let odd = [
        "",
        "<",
        "<components/>",
        "<components><component/></components>",
        "<components><component><id/></component></components>",
        "<components><component><id>\u{0}</id></component></components>",
        "<components><component><id>a</id><releases><release version=\"\" date=\"x\"/></releases></component></components>",
        "<components><component><id>a</id><custom><value/></custom></component></components>",
        "\u{feff}<components><component><id>é</id></component></components>",
        deep.as_str(),
        long_attr.as_str(),
    ];
    for text in odd {
        let _ = strict.read_collection(text);
        let _ = LimitedMetainfo::default().read_collection(text);
    }
}

#[test]
fn the_default_is_bounded() {
    // Foreign data: nobody gets an unbounded reader by default.
    assert_eq!(ReadLimits::default(), ReadLimits::untrusted());
    assert_eq!(LimitedMetainfo::default().limits(), ReadLimits::untrusted());
    assert!(ReadLimits::untrusted().max_bytes().is_some());
    assert!(ReadLimits::untrusted().max_nodes().is_some());
}

/// The unbounded reader exists only behind the Cargo feature `unlimited` (off by default): a consumer must switch it on by name.
#[cfg(feature = "unlimited")]
#[test]
fn the_unbounded_reader_has_a_name_and_a_feature() {
    use fs_format_appstream::UnlimitedMetainfo;
    assert_eq!(ReadLimits::unlimited().max_bytes(), None);
    assert_eq!(ReadLimits::unlimited().max_nodes(), None);
    let many = format!(
        "<components>{}</components>",
        "<component><id>a</id></component>".repeat(1_000)
    );
    let few = LimitedMetainfo::new(ReadLimits::default().with_max_nodes(100).unwrap());
    assert!(few.read_collection(&many).is_err());
    assert!(UnlimitedMetainfo.read_collection(&many).is_ok());
    assert!(
        LimitedMetainfo::new(ReadLimits::unlimited())
            .read_collection(&many)
            .is_ok()
    );
}
