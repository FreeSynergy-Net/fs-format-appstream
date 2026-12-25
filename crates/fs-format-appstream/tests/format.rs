//! Format level tests of the reader (from the pure XML cases of `fs-packages-catalog` tests/catalog.rs, format2.rs, details.rs,
//! rewritten for the library view), plus the cases of the `fs-starter` manifest.

use fs_format_appstream::{
    Compare, ComponentKind, LimitedMetainfo, Metainfo, RelationKind, flat_text,
};

fn coll(xml: &str) -> fs_format_appstream::Collection {
    LimitedMetainfo::default().read_collection(xml).unwrap()
}

#[test]
fn broken_xml_and_a_wrong_root_are_errors() {
    assert!(
        LimitedMetainfo::default()
            .read_collection("<components>")
            .is_err()
    );
    assert!(
        LimitedMetainfo::default()
            .read_collection("<other/>")
            .is_err()
    );
    assert!(
        LimitedMetainfo::default()
            .read_component("<components/>")
            .is_err()
    );
}

#[test]
fn serial_and_expiry_are_read_when_present_and_kept_when_unreadable() {
    let c = coll(r#"<components version="1.0" fs-serial="42" fs-expires="1790000000"/>"#);
    assert_eq!((c.fs_serial, c.fs_expires), (Some(42), Some(1_790_000_000)));
    let c = coll(r#"<components version="1.0"/>"#);
    assert_eq!((c.fs_serial, c.fs_expires), (None, None));
    let c = coll(r#"<components fs-serial="x" other="y"/>"#);
    assert_eq!(c.fs_serial, None);
    assert_eq!(
        c.other_attributes,
        [
            ("fs-serial".into(), "x".into()),
            ("other".into(), "y".into())
        ]
    );
}

#[test]
fn a_component_without_id_is_listed_and_the_others_are_still_returned() {
    let c = coll(
        r#"<components><component><id>a</id></component>
<component><name>no id</name></component>
<component type="service"><id>d</id></component></components>"#,
    );
    let ids: Vec<_> = c.components.iter().map(|x| x.id.as_str()).collect();
    assert_eq!(ids, ["a", "d"]);
    assert_eq!(c.errors.len(), 1);
    assert_eq!((c.errors[0].index, c.errors[0].id.as_deref()), (1, None));
}

#[test]
fn a_release_without_version_does_not_hide_the_good_release() {
    let c = coll(
        r#"<components><component><id>a</id><releases>
<release date="2020-01-01"><artifacts><artifact><location>old</location></artifact></artifacts></release>
<release version="1.0.0"><artifacts><artifact><location>new</location></artifact></artifacts></release></releases></component></components>"#,
    );
    assert_eq!(c.errors, []);
    let r = &c.components[0].releases;
    assert_eq!(
        (r.len(), r[0].version.as_deref(), r[1].version.as_deref()),
        (2, None, Some("1.0.0"))
    );
    assert_eq!(r[0].artifacts[0].locations, ["old"]);
    assert_eq!(
        c.components[0].warnings,
        ["release number 0 has no version"]
    );
}

#[test]
fn an_unreadable_size_keeps_its_text_and_the_component() {
    let c = coll(
        r#"<components><component><id>a</id><releases><release version="1"><artifacts><artifact><location>l</location><size type="download">big</size><size type="installed"> 7 </size></artifact></artifacts></release></releases></component></components>"#,
    );
    assert_eq!(c.errors, []);
    let x = &c.components[0];
    let sizes = &x.releases[0].artifacts[0].sizes;
    assert_eq!((sizes[0].bytes, sizes[0].text.as_str()), (None, "big"));
    assert_eq!((sizes[1].bytes, sizes[1].text.as_str()), (Some(7), "7"));
    assert_eq!(x.warnings.len(), 1);
}

#[test]
fn an_unreadable_width_keeps_the_attribute_text_and_the_component() {
    let c = coll(
        r#"<components><component><id>a</id><icon type="remote" width="64px" height="64">u</icon>
<screenshots><screenshot><image width="-1">i</image></screenshot></screenshots></component></components>"#,
    );
    assert_eq!(c.errors, []);
    let x = &c.components[0];
    assert_eq!((x.icons[0].width, x.icons[0].height), (None, Some(64)));
    assert_eq!(
        x.icons[0].other_attributes,
        [("width".into(), "64px".into())]
    );
    let i = &x.screenshots[0].images[0];
    assert_eq!(
        (i.width, i.other_attributes.clone()),
        (None, vec![("width".into(), "-1".into())])
    );
    assert_eq!(x.warnings.len(), 2);
}

#[test]
fn a_custom_value_without_key_is_skipped_and_named() {
    let c = coll(
        r#"<components><component><id>a</id><custom><value>orphan</value><value key="fs:kind">program</value></custom></component></components>"#,
    );
    assert_eq!(c.errors, []);
    let x = &c.components[0];
    assert_eq!(
        x.custom.values,
        [("fs:kind".to_owned(), "program".to_owned())]
    );
    assert_eq!(x.warnings.len(), 1);
    assert!(x.warnings[0].contains("orphan"));
}

#[test]
fn kinds_are_open_and_the_default_is_generic() {
    let c = coll(
        r#"<components><component type="service"><id>a</id></component><component type="theme-x"><id>b</id></component><component><id>c</id></component></components>"#,
    );
    let kinds: Vec<_> = c.components.iter().map(|x| x.kind.clone()).collect();
    assert_eq!(
        kinds,
        [
            ComponentKind::Service,
            ComponentKind::Other("theme-x".into()),
            ComponentKind::Generic
        ]
    );
}

#[test]
fn custom_keeps_repeated_keys_and_every_artifact_attribute() {
    let c = coll(
        r#"<components><component><id>t</id><releases><release version="1.0.0" type="development"><artifacts>
<artifact type="binary" platform="x86_64-linux-gnu" fs-format="rpm" fs-signature="app.asc" fs-other="o"><location>app.rpm</location><checksum type="sha256">2</checksum><checksum type="sha512">9</checksum><size type="download">1000</size><size type="installed">4096</size></artifact>
<artifact type="source"><location>src</location></artifact></artifacts></release></releases>
<custom><value key="fs:requires">a@1</value><value key="fs:requires">b@2</value><value key="fs:x"/></custom></component></components>"#,
    );
    let t = &c.components[0];
    assert_eq!(
        t.custom.all("fs:requires").collect::<Vec<_>>(),
        ["a@1", "b@2"]
    );
    assert_eq!(t.custom.first("fs:x"), Some(""));
    let r = &t.releases[0];
    assert_eq!(r.kind.as_deref(), Some("development"));
    let a = &r.artifacts[0];
    assert_eq!(
        (a.fs_format.as_deref(), a.fs_signature.as_deref()),
        (Some("rpm"), Some("app.asc"))
    );
    assert_eq!(a.other_attributes, [("fs-other".into(), "o".into())]);
    assert_eq!(a.checksums.len(), 2);
    assert_eq!(
        (a.sizes[0].bytes, a.sizes[1].kind.as_str(), a.sizes[1].bytes),
        (Some(1000), "installed", Some(4096))
    );
    assert_eq!(r.artifacts[1].kind.as_deref(), Some("source"));
}

#[test]
fn texts_come_in_languages_and_markup_is_kept() {
    let c = coll(
        r#"<components><component><id>x</id><name>Plain</name><name xml:lang="de">Einfach</name>
<summary>One   line</summary><description xml:lang="en"><p>Hello <em>big</em> world</p><ul><li>a</li></ul></description></component></components>"#,
    );
    let x = &c.components[0];
    assert_eq!(x.name.exact(None), Some("Plain"));
    assert_eq!(x.name.exact(Some("de")), Some("Einfach"));
    assert_eq!(x.summary.exact(None), Some("One line"));
    let d = x.description.exact(Some("en")).unwrap();
    assert_eq!(d, "<p>Hello <em>big</em> world</p><ul><li>a</li></ul>");
    assert_eq!(flat_text(d), "Hello big world a");
}

#[test]
fn icons_screenshots_urls_and_media_types() {
    let c = coll(
        r#"<components><component><id>x</id><url type="homepage">https://e.org</url><icon type="remote" fs-sha256="h" width="64">https://e.org/i.png</icon><icon type="stock">x</icon>
<project_license>MIT</project_license><provides><mediatype>text/calendar</mediatype><mediatype>text/vcard</mediatype></provides>
<screenshots><screenshot type="default"><image type="source" fs-sha256="h1" fs-license="MIT" fs-source="https://maker.example/s.png" height="9">https://e.org/1.png</image>
<caption>Main window</caption><caption xml:lang="de">Hauptfenster</caption></screenshot><screenshot><image>https://e.org/2.png</image></screenshot></screenshots></component></components>"#,
    );
    let x = &c.components[0];
    assert_eq!(x.urls[0].value, "https://e.org");
    assert_eq!(
        (x.icons[0].fs_sha256.as_deref(), x.icons[0].width),
        (Some("h"), Some(64))
    );
    assert_eq!(x.icons[1].fs_sha256, None);
    assert_eq!(x.project_license.as_deref(), Some("MIT"));
    assert_eq!(x.media_types, ["text/calendar", "text/vcard"]);
    let s = &x.screenshots[0];
    assert!(s.default);
    let i = &s.images[0];
    assert_eq!(
        (i.fs_sha256.as_deref(), i.fs_license.as_deref(), i.height),
        (Some("h1"), Some("MIT"), Some(9))
    );
    assert_eq!(i.fs_source.as_deref(), Some("https://maker.example/s.png"));
    assert_eq!(s.caption.exact(Some("de")), Some("Hauptfenster"));
    assert!(!x.screenshots[1].default);
}

#[test]
fn a_single_manifest_with_relations_version_and_compare() {
    let x = LimitedMetainfo::default()
        .read_component(
            r#"<component type="addon"><id>fs-forms-simple</id><extends>fs-forms</extends>
<requires><id version="0.2.0" compare="ge">fs-forms</id><id compare="weird">z</id><kernel>Linux</kernel></requires>
<recommends><id>r</id></recommends>
<custom><value key="fs:kind">frontend</value><value key="fs:requires">history@>=0.1.0</value><value key="fs:requires">tasks@>=0.2.0</value></custom></component>"#,
        )
        .unwrap();
    assert_eq!(x.kind, ComponentKind::Addon);
    assert_eq!(x.extends, ["fs-forms"]);
    assert_eq!(x.relations.len(), 2);
    let req = &x.relations[0];
    assert_eq!(req.kind, RelationKind::Requires);
    assert_eq!(req.items[0].version.as_deref(), Some("0.2.0"));
    assert_eq!(req.items[0].compare, Some(Compare::Ge));
    assert_eq!(req.items[1].compare, Some(Compare::Other("weird".into())));
    assert_eq!(
        (req.items[2].item.as_str(), req.items[2].value.as_str()),
        ("kernel", "Linux")
    );
    assert_eq!(x.relations[1].kind, RelationKind::Recommends);
    assert_eq!(x.custom.all("fs:requires").count(), 2);
    assert!(
        LimitedMetainfo::default()
            .read_component("<component><name>x</name></component>")
            .is_err()
    );
}
