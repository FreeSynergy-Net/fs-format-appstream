//! Values built by hand for the writer rows: one component that uses every field the reader delivers.

#![allow(dead_code)]

use fs_format_appstream::{
    Artifact, Bundle, BundleKind, Checksum, Collection, Compare, Component, ComponentKind,
    ContentLevel, ContentRating, DescriptionBlock, Developer, Foreign, Icon, Image, Keyword,
    Language, Launchable, LaunchableKind, Provided, ProvidedKind, Relation, RelationItem,
    RelationKind, Release, Replaced, Screenshot, Size,
};

fn foreign(name: &str, attributes: &[(&str, &str)], text: &str, children: Vec<Foreign>) -> Foreign {
    let mut part = Foreign::new(name);
    part.attributes = pairs(attributes);
    text.clone_into(&mut part.text);
    part.children = children;
    part
}

fn pairs(list: &[(&str, &str)]) -> Vec<(String, String)> {
    list.iter()
        .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
        .collect()
}

fn texts(list: &[(Option<&str>, &str)]) -> Vec<(Option<String>, String)> {
    list.iter()
        .map(|(language, text)| (language.map(str::to_owned), (*text).to_owned()))
        .collect()
}

fn release() -> Release {
    let mut release = Release::new(Some("1.2.0".into()));
    release.kind = Some("stable".into());
    release.date = Some("2026-12-01".into());
    release.timestamp = Some("1796083200".into());
    release.description.texts = texts(&[(None, "<p>Fixed &lt;things&gt;</p>")]);
    release.other_attributes = pairs(&[("urgency", "high")]);
    release.foreign = vec![foreign(
        "url",
        &[("type", "details")],
        "https://example.org/1.2.0",
        vec![],
    )];
    let mut artifact = Artifact::new();
    artifact.kind = Some("binary".into());
    artifact.platform = Some("x86_64-linux-gnu".into());
    artifact.fs_format = Some("rpm".into());
    artifact.fs_signature = Some("https://example.org/full-1.2.0.rpm.asc".into());
    artifact.locations = vec![
        "https://example.org/full-1.2.0.rpm".into(),
        "https://mirror.example.org/full-1.2.0.rpm".into(),
    ];
    artifact.checksums = vec![
        Checksum::new("sha256", "ab12"),
        Checksum::new("blake3", "cd34"),
    ];
    artifact.sizes = vec![
        Size::from_text("download", "12383585"),
        Size::from_text("installed", "45000000"),
    ];
    artifact.other_attributes = pairs(&[("fs-extra", "y")]);
    artifact.foreign = vec![foreign("fs-note", &[], "kept", vec![])];
    release.artifacts = vec![artifact, Artifact::new()];
    release
}

fn screenshots() -> Vec<Screenshot> {
    let mut main = Screenshot::new();
    main.default = true;
    let mut source = Image::new("https://example.org/shot.jxl");
    source.kind = Some("source".into());
    source.width = Some(1920);
    source.height = Some(1080);
    source.fs_sha256 = Some("ef56".into());
    source.fs_license = Some("CC-BY-4.0".into());
    source.fs_source = Some("own picture".into());
    source.other_attributes = pairs(&[("scale", "2")]);
    let mut thumbnail = Image::new("https://example.org/thumb.jxl");
    thumbnail.kind = Some("thumbnail".into());
    main.images = vec![source, thumbnail];
    main.caption.texts = texts(&[(None, "The main window"), (Some("de"), "Das Hauptfenster")]);
    main.other_attributes = pairs(&[("environment", "gnome")]);
    main.foreign = vec![foreign(
        "video",
        &[("codec", "av1")],
        "https://example.org/clip.webm",
        vec![],
    )];
    vec![main, Screenshot::new()]
}

fn relations() -> Vec<Relation> {
    let mut requires = Relation::new(RelationKind::Requires);
    let mut base = RelationItem::new("id", "org.example.Base");
    base.version = Some("1.2".into());
    base.compare = Some(Compare::Ge);
    let mut odd = RelationItem::new("kernel", "Linux");
    odd.version = Some("6".into());
    odd.compare = Some(Compare::Other("newer".into()));
    requires.items = vec![base, odd, RelationItem::new("memory", "2048")];
    let mut recommends = Relation::new(RelationKind::Recommends);
    recommends.items = vec![RelationItem::new("control", "keyboard")];
    vec![requires, recommends, Relation::new(RelationKind::Supports)]
}

/// What the component offers and how it is shipped and started.
fn offers(c: &mut Component) {
    let mut dbus = Provided::new(ProvidedKind::Dbus, "org.example.Full");
    dbus.attributes = pairs(&[("type", "system")]);
    c.provides = vec![
        Provided::new(ProvidedKind::MediaType, "text/x-example"),
        Provided::new(ProvidedKind::Binary, "full"),
        dbus,
        Provided::new(ProvidedKind::Other("fs-capability".into()), "editor"),
    ];
    c.media_types = vec!["text/x-example".into()];
    c.extends = vec!["org.example.Base".into()];
    let mut old = Replaced::new("org.example.Old");
    old.below = Some("2.0".into());
    old.kind = Some("app".into());
    c.replaces = vec![old, Replaced::new("org.example.Older")];
    c.relations = relations();
    c.categories = vec!["Utility".into(), "Development".into()];
    c.keywords = vec![
        Keyword::new(None, "example"),
        Keyword::new(Some("de".into()), "Beispiel"),
    ];
    c.launchables = vec![Launchable::new(
        LaunchableKind::DesktopId,
        "org.example.Full.desktop",
    )];
    let mut bundle = Bundle::new(BundleKind::Flatpak, "app/org.example.Full/x86_64/stable");
    bundle.runtime = Some("org.freedesktop.Platform/x86_64/24.08".into());
    bundle.sdk = Some("org.freedesktop.Sdk/x86_64/24.08".into());
    bundle.other_attributes = pairs(&[("fs-extra", "z")]);
    c.bundles = vec![bundle];
}

/// A component that uses every field the reader delivers (`warnings` stays empty: nothing in it makes the reader warn).
pub fn rich() -> Component {
    let mut c = Component::new("org.example.Full", ComponentKind::DesktopApplication);
    c.name.texts = texts(&[(None, "Full Example"), (Some("de"), "Volles Beispiel")]);
    c.summary.texts = texts(&[(None, "Shows & tells <everything> \"quoted\" and 'single'")]);
    c.description.texts = texts(&[
        (
            None,
            "<p>One &amp; two</p>\n      <ul><li>A</li><li>B</li></ul>",
        ),
        (Some("de"), "<p>Eins</p>"),
    ]);
    c.description_blocks.texts = vec![
        (
            None,
            vec![
                DescriptionBlock::Paragraph("One & two".into()),
                DescriptionBlock::Unordered(vec!["A".into(), "B".into()]),
            ],
        ),
        (
            Some("de".into()),
            vec![DescriptionBlock::Paragraph("Eins".into())],
        ),
    ];
    c.project_license = Some("MIT OR Apache-2.0".into());
    c.metadata_license = Some("CC0-1.0".into());
    let mut developer = Developer::new();
    developer.id = Some("example.org".into());
    developer.name.texts = texts(&[(None, "Example Org"), (Some("de"), "Beispiel GmbH")]);
    c.developer = Some(developer);
    c.urls = vec![fs_format_appstream::Url::new(
        "homepage",
        "https://example.org/?a=1&b=2",
    )];
    let mut remote = Icon::new("remote", "https://example.org/icon.png");
    (remote.width, remote.height, remote.scale) = (Some(64), Some(64), Some(2));
    remote.fs_sha256 = Some("0123abcd".into());
    remote.other_attributes = pairs(&[("fs-extra", "x \"quoted\" & 'single'\tTab\nline\rreturn")]);
    c.icons = vec![remote, Icon::new("stock", "org.example.Full")];
    c.screenshots = screenshots();
    c.releases = vec![release(), Release::new(Some("1.0.0".into()))];
    offers(&mut c);
    let mut rating = ContentRating::new("oars-1.1");
    rating.attributes = vec![
        ("violence-cartoon".into(), ContentLevel::None),
        ("language-humor".into(), ContentLevel::Mild),
        ("x-custom".into(), ContentLevel::Other("extreme".into())),
    ];
    c.content_ratings = vec![rating, ContentRating::new("")];
    let mut german = Language::new("de");
    german.percentage = Some(95);
    c.languages = vec![german, Language::new("fr")];
    c.pkgnames = vec!["full".into(), "full-data".into()];
    c.source_pkgname = Some("full-src".into());
    c.custom.values = pairs(&[
        ("fs:requires", "a"),
        ("fs:kind", "program"),
        ("fs:requires", "b"),
        ("fs:empty", ""),
    ]);
    c.metadata.values = pairs(&[("X-Key", "value")]);
    c.foreign = vec![
        foreign(
            "branding",
            &[],
            "",
            vec![foreign(
                "color",
                &[("type", "primary"), ("scheme_preference", "light")],
                "#ff00ff",
                vec![],
            )],
        ),
        foreign(
            "agreement",
            &[("type", "eula")],
            "",
            vec![foreign(
                "agreement_section",
                &[("xml:lang", "de")],
                "Text with & sign",
                vec![],
            )],
        ),
        foreign(
            "mixed",
            &[],
            "own text",
            vec![foreign("inner", &[], "", vec![])],
        ),
    ];
    c
}

/// A collection with the rich component, a minimal one and every root attribute.
pub fn collection() -> Collection {
    let mut collection = Collection::new();
    collection.version = Some("1.0".into());
    collection.origin = Some("example".into());
    collection.fs_serial = Some(42);
    collection.fs_expires = Some(1_798_742_494);
    collection.other_attributes = pairs(&[
        ("fs-signed-by", "key 1 & co"),
        ("fs-serial-note", "not a number"),
    ]);
    collection.components = vec![
        rich(),
        Component::new("org.example.Min", ComponentKind::Service),
    ];
    collection
}
