//! Two behaviours the first consumer (the package catalog) relies on: the catalog numbers are digits only, and a checksum text reaches the consumer as written.

use fs_format_appstream::{LimitedMetainfo, Metainfo};

fn read(xml: &str) -> fs_format_appstream::Collection {
    LimitedMetainfo::default().read_collection(xml).unwrap()
}

#[test]
fn a_catalog_number_is_digits_only_anything_else_is_kept_as_written() {
    let c = read(r#"<components fs-serial="42" fs-expires="1700000000"></components>"#);
    assert_eq!((c.fs_serial, c.fs_expires), (Some(42), Some(1_700_000_000)));
    for bad in ["+5", " 5", "5 ", "-5", "1_000", "", "0x10", "5.0"] {
        let xml = format!(r#"<components fs-serial="{bad}" fs-expires="{bad}"></components>"#);
        let c = read(&xml);
        assert_eq!((c.fs_serial, c.fs_expires), (None, None), "{bad:?}");
        assert!(
            c.other_attributes
                .iter()
                .any(|(k, v)| k == "fs-serial" && v == bad),
            "{bad:?} is kept as written"
        );
    }
}

#[test]
fn a_checksum_with_space_or_line_break_around_it_reaches_the_consumer_unchanged() {
    let c = read(
        "<components><component><id>a</id><releases><release version=\"1\"><artifacts><artifact><location>l</location><checksum type=\"sha256\"> abc\n</checksum></artifact></artifacts></release></releases></component></components>",
    );
    let sum = &c.components[0].releases[0].artifacts[0].checksums[0];
    assert_eq!(sum.kind, "sha256");
    assert_eq!(sum.value, " abc\n");
}
