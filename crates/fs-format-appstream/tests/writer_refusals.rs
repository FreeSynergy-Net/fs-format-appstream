//! The writer: the escaping rule, and data it cannot write is refused with the field named, never dropped.

mod common;

use fs_format_appstream::{
    Collection, Component, ComponentError, ComponentKind, DescriptionBlock, Foreign,
    LimitedMetainfo, Metainfo, Size, WriteError, write_collection, write_component,
};

/// What the message must name, and the change that makes the component unwritable.
type Case = (&'static str, fn(&mut Component));

fn refused(component: &Component) -> WriteError {
    let error = write_component(component).unwrap_err();
    assert_eq!(error.component.as_deref(), Some(component.id.as_str()));
    // A collection with the same component is refused the same way.
    let mut collection = Collection::new();
    collection.components.push(component.clone());
    assert_eq!(write_collection(&collection).unwrap_err(), error);
    error
}

fn bare() -> Component {
    Component::new("org.example.A", ComponentKind::Generic)
}

#[test]
fn text_and_attributes_are_escaped_by_one_rule() {
    let mut component = bare();
    component
        .summary
        .texts
        .push((None, "a & b < c > d \"e\" 'f'".into()));
    component
        .urls
        .push(fs_format_appstream::Url::new("homepage", "line\rreturn"));
    component
        .custom
        .values
        .push(("k\"ey".into(), String::new()));
    let mut icon = fs_format_appstream::Icon::new("stock", "x");
    icon.other_attributes
        .push(("fs-extra".into(), "1 & 2 < 3 > 0 \"q\" 's'\tt\nn\rr".into()));
    component.icons.push(icon);
    let written = write_component(&component).unwrap();
    assert!(written.contains("<summary>a &amp; b &lt; c &gt; d \"e\" 'f'</summary>"));
    assert!(written.contains(">line&#13;return</url>"));
    assert!(
        written.contains("fs-extra=\"1 &amp; 2 &lt; 3 &gt; 0 &quot;q&quot; 's'&#9;t&#10;n&#13;r\"")
    );
    assert!(written.contains("<value key=\"k&quot;ey\"/>"));
    assert_eq!(
        LimitedMetainfo::default().read_component(&written).unwrap(),
        component
    );
}

#[test]
fn a_character_xml_cannot_carry_is_refused_in_text_and_attribute() {
    for bad in ['\u{0}', '\u{1}', '\u{B}', '\u{1F}', '\u{FFFE}', '\u{FFFF}'] {
        let mut component = bare();
        component.name.texts.push((None, format!("a{bad}b")));
        let error = refused(&component);
        assert!(
            error.message.contains(&format!("U+{:04X}", u32::from(bad))),
            "{error}"
        );
        let mut component = bare();
        component
            .metadata
            .values
            .push(("key".into(), String::new()));
        component
            .metadata
            .values
            .push((format!("k{bad}"), String::new()));
        assert!(write_component(&component).is_err());
    }
    // Allowed control characters: tab and line feed in a text that keeps them (a release date is an attribute kept as written).
    let mut component = bare();
    let mut release = fs_format_appstream::Release::new(Some("1".into()));
    release.date = Some("2026\t01\n01".into());
    component.releases.push(release);
    let written = write_component(&component).unwrap();
    assert_eq!(
        LimitedMetainfo::default().read_component(&written).unwrap(),
        component
    );
}

#[test]
fn a_value_the_reader_would_read_differently_is_refused_with_its_field() {
    let cases: Vec<Case> = vec![
        ("name", |c| c.name.texts.push((None, " padded".into()))),
        ("name", |c| c.name.texts.push((None, "two  blanks".into()))),
        ("project_license", |c| {
            c.project_license = Some(String::new());
        }),
        ("kind", |c| c.kind = ComponentKind::Other("service".into())),
        ("media_types", |c| c.media_types.push("text/plain".into())),
        ("description_blocks", |c| {
            c.description.texts.push((None, "<p>One</p>".into()));
            c.description_blocks
                .texts
                .push((None, vec![DescriptionBlock::Paragraph("Other".into())]));
        }),
        // A foreign part with a name the reader files elsewhere changes that field.
        ("summary", |c| c.foreign.push(Foreign::new("summary"))),
        ("releases", |c| {
            let mut release = fs_format_appstream::Release::new(Some("1".into()));
            let mut artifact = fs_format_appstream::Artifact::new();
            let mut size = Size::from_text("download", "10");
            size.bytes = Some(11);
            artifact.sizes.push(size);
            release.artifacts.push(artifact);
            c.releases.push(release);
        }),
    ];
    for (field, change) in cases {
        let mut component = common::rich();
        change(&mut component);
        let error = refused(&component);
        assert!(
            error.message.contains(&format!("`{field}`")),
            "{field}: {error}"
        );
    }
}

#[test]
fn names_attributes_and_markup_that_xml_does_not_allow_are_refused() {
    let cases: Vec<Case> = vec![
        ("twice", |c| {
            let mut icon = fs_format_appstream::Icon::new("stock", "x");
            icon.width = Some(5);
            icon.other_attributes.push(("width".into(), "6".into()));
            c.icons.push(icon);
        }),
        ("attribute name", |c| {
            let mut part = Foreign::new("x");
            part.attributes.push(("a b".into(), "1".into()));
            c.foreign.push(part);
        }),
        ("attribute name", |c| {
            let mut part = Foreign::new("x");
            part.attributes.push(("other:lang".into(), "1".into()));
            c.foreign.push(part);
        }),
        ("element name", |c| c.foreign.push(Foreign::new("1st"))),
        ("element name", |c| c.foreign.push(Foreign::new("x:y"))),
        ("well-formed", |c| {
            c.description.texts.push((None, "<p>open".into()));
        }),
        ("well-formed", |c| {
            c.description
                .texts
                .push((None, "</description><id>other</id><description>".into()));
        }),
        ("nested deeper", |c| {
            let mut part = Foreign::new("level");
            for _ in 0..20 {
                let mut outer = Foreign::new("level");
                outer.children.push(part);
                part = outer;
            }
            c.foreign.push(part);
        }),
    ];
    for (words, change) in cases {
        let mut component = bare();
        change(&mut component);
        let error = refused(&component);
        assert!(error.message.contains(words), "{words}: {error}");
    }
}

#[test]
fn the_collection_refuses_errors_and_root_attributes_that_read_back_differently() {
    let mut collection = common::collection();
    collection
        .errors
        .push(ComponentError::new(3, None, "component has no <id>"));
    let error = write_collection(&collection).unwrap_err();
    assert_eq!(error.component, None);
    assert!(error.message.contains("could not be read"));
    for (key, value) in [
        ("version", "2"),
        ("fs-expires", "12"),
        ("xml:lang", "de"),
        ("fs-signed-by", "again"),
    ] {
        let mut collection = common::collection();
        collection.version = None;
        collection.fs_expires = None;
        collection.other_attributes.push((key.into(), value.into()));
        assert!(write_collection(&collection).is_err(), "{key}");
    }
}
