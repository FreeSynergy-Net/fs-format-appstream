//! The real catalog format (excerpt of `FreeSynergy-Net/Catalog` e64ce1b): nothing is lost, nothing is refused.

use fs_format_appstream::{ComponentKind, LimitedMetainfo, Metainfo};

const XML: &str = include_str!("data/catalog-excerpt.xml");

#[test]
fn the_real_catalog_is_read_completely() {
    let c = LimitedMetainfo::default().read_collection(XML).unwrap();
    assert_eq!(c.version.as_deref(), Some("1.0"));
    assert_eq!(c.origin.as_deref(), Some("freesynergy"));
    assert_eq!(
        (c.fs_serial, c.fs_expires),
        (Some(1_795_718_494), Some(1_798_742_494))
    );
    assert_eq!(c.other_attributes, []);
    assert_eq!(c.errors, []);
    let ids: Vec<_> = c.components.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["fs-packages", "fs-tasks", "zentinel"]);
    // `service` is a kind, not an error.
    assert_eq!(c.components[2].kind, ComponentKind::Service);
    assert_eq!(c.components[0].kind, ComponentKind::DesktopApplication);
}

#[test]
fn every_custom_value_and_every_artifact_of_the_file_arrives() {
    let c = LimitedMetainfo::default().read_collection(XML).unwrap();
    let custom: usize = c.components.iter().map(|x| x.custom.values.len()).sum();
    let artifacts: usize = c
        .components
        .iter()
        .flat_map(|x| &x.releases)
        .map(|r| r.artifacts.len())
        .sum();
    assert_eq!(custom, XML.matches("<value ").count());
    assert_eq!(artifacts, XML.matches("<artifact ").count());
    assert!(custom >= 12 && artifacts >= 6);
}

#[test]
fn custom_artifact_and_text_details_are_exact() {
    let c = LimitedMetainfo::default().read_collection(XML).unwrap();
    let z = &c.components[2];
    assert_eq!(z.custom.first("fs:min-store"), Some("0.0.13"));
    assert_eq!(z.custom.first("fs:maker"), Some("Zentinel project"));
    assert_eq!(z.custom.first("fs:provides"), Some("gateway.reverse-proxy"));
    let p = &c.components[0];
    assert_eq!(p.custom.first("fs:kind"), Some("program"));
    let arts = &p.releases[0].artifacts;
    let rpm = arts
        .iter()
        .find(|a| {
            a.fs_format.as_deref() == Some("rpm")
                && a.platform.as_deref() == Some("x86_64-linux-gnu")
        })
        .unwrap();
    assert!(rpm.fs_signature.as_deref().unwrap().ends_with(".rpm.asc"));
    assert_eq!(rpm.sizes[0].bytes, Some(12_383_585));
    assert_eq!(rpm.checksums[0].kind, "sha256");
    assert_eq!(p.releases[0].version.as_deref(), Some("0.0.22"));
    assert_eq!(p.releases[0].date.as_deref(), Some("2026-11-17"));
    assert_eq!(p.urls[0].kind, "homepage");
    assert_eq!(p.name.exact(None), Some("FreeSynergy.Packages"));
    assert!(
        p.description
            .exact(Some("de"))
            .unwrap()
            .starts_with("<p>FreeSynergy Packages: Programme")
    );
    assert!(
        fs_format_appstream::flat_text(p.description.exact(Some("en")).unwrap())
            .starts_with("FreeSynergy Packages: install")
    );
}
