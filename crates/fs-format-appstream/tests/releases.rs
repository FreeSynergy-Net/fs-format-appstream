//! Releases and artifacts: the fields a mutant could drop silently (date, timestamp, description, locations, other attributes).

use fs_format_appstream::{Collection, LimitedMetainfo, Metainfo};

fn read(xml: &str) -> Collection {
    LimitedMetainfo::default().read_collection(xml).unwrap()
}

#[test]
fn a_release_keeps_version_kind_and_date_as_written() {
    let c = read(
        r#"<components><component><id>a</id><releases>
<release version="1.2" type="development" date="2026-01-02" urgency="high"/></releases></component></components>"#,
    );
    let r = &c.components[0].releases[0];
    assert_eq!(r.version.as_deref(), Some("1.2"));
    assert_eq!(r.kind.as_deref(), Some("development"));
    assert_eq!(r.date.as_deref(), Some("2026-01-02"));
    assert_eq!(
        r.other_attributes,
        [("urgency".to_owned(), "high".to_owned())]
    );
}

#[test]
fn a_timestamp_is_kept_apart_from_the_date() {
    let c = read(
        r#"<components><component><id>a</id><releases>
<release version="1" timestamp="1700000000"/></releases></component></components>"#,
    );
    let r = &c.components[0].releases[0];
    assert_eq!(r.timestamp.as_deref(), Some("1700000000"));
    assert_eq!(r.date, None);
}

#[test]
fn a_release_with_both_keeps_both() {
    let c = read(
        r#"<components><component><id>a</id><releases>
<release version="1" date="2026-01-02" timestamp="1700000000"/></releases></component></components>"#,
    );
    let r = &c.components[0].releases[0];
    assert_eq!(r.date.as_deref(), Some("2026-01-02"));
    assert_eq!(r.timestamp.as_deref(), Some("1700000000"));
}

#[test]
fn a_release_without_version_is_still_returned() {
    let c = read(
        "<components><component><id>a</id><releases><release date=\"2026-01-02\"/></releases></component></components>",
    );
    let r = &c.components[0].releases[0];
    assert_eq!(r.version, None);
    assert_eq!(r.date.as_deref(), Some("2026-01-02"));
}

#[test]
fn an_artifact_keeps_its_locations_platform_and_our_attributes() {
    let c = read(
        r#"<components><component><id>a</id><releases><release version="1"><artifacts>
<artifact type="binary" platform="x86_64-linux-gnu" fs-format="rpm" fs-signature="https://e/s.sig">
<location>https://e/a.rpm</location><location>https://m/a.rpm</location></artifact>
</artifacts></release></releases></component></components>"#,
    );
    let a = &c.components[0].releases[0].artifacts[0];
    assert_eq!(a.kind.as_deref(), Some("binary"));
    assert_eq!(a.platform.as_deref(), Some("x86_64-linux-gnu"));
    assert_eq!(a.fs_format.as_deref(), Some("rpm"));
    assert_eq!(a.fs_signature.as_deref(), Some("https://e/s.sig"));
    assert_eq!(a.locations, ["https://e/a.rpm", "https://m/a.rpm"]);
}

/// The one rule for an element this crate has no name for: it is KEPT whole (`foreign`), never dropped and never silently lost,
/// below the component, a release, an artifact and a screenshot alike; below `max_foreign_depth` it is named in `warnings`.
#[test]
fn an_unknown_element_is_kept_below_release_artifact_and_screenshot() {
    let c = read(
        r#"<components><component><id>a</id>
<releases><release version="1"><weird>w</weird>
<artifacts><artifact type="binary"><location>http://x/y</location><odd a="1">z</odd></artifact></artifacts></release></releases>
<screenshots><screenshot><image type="source">http://i</image><mystery/></screenshot></screenshots></component></components>"#,
    );
    let comp = &c.components[0];
    assert_eq!(comp.releases[0].foreign[0].name, "weird");
    let artifact = &comp.releases[0].artifacts[0];
    assert_eq!(artifact.locations, ["http://x/y"]);
    assert_eq!(
        artifact.foreign.len(),
        1,
        "the unknown child of <artifact> is kept"
    );
    assert_eq!(artifact.foreign[0].name, "odd");
    assert_eq!(artifact.foreign[0].text.trim(), "z");
    assert_eq!(comp.screenshots[0].foreign[0].name, "mystery");
}
