//! Row of the unbounded reader: it is not on the path of fetched input. The only way to the unbounded limits is the Cargo feature
//! `unlimited` (off by default), and no default or constructor of this crate reaches it. A source scan keeps it that way.
//!
//! Pattern: Example-based source scan + behaviour; mutant: `ReadLimits::untrusted()` -> `ReadLimits::unlimited()` in `Default` -> red.

use std::fs;
use std::path::Path;

use fs_format_appstream::{LimitedMetainfo, Metainfo, ReadLimits};

fn source_files(dir: &Path, out: &mut Vec<std::path::PathBuf>) {
    for entry in fs::read_dir(dir).unwrap() {
        let path = entry.unwrap().path();
        if path.is_dir() {
            source_files(&path, out);
        } else if path.extension().is_some_and(|e| e == "rs") {
            out.push(path);
        }
    }
}

#[test]
fn only_the_feature_gated_items_name_the_unbounded_limits() {
    let mut files = Vec::new();
    source_files(
        &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
        &mut files,
    );
    for file in files {
        let text = fs::read_to_string(&file).unwrap();
        let lines: Vec<&str> = text.lines().collect();
        for (at, line) in lines.iter().enumerate() {
            let code = line.split("//").next().unwrap_or("");
            let names =
                code.contains("ReadLimits::unlimited()") || code.contains("UnlimitedMetainfo;");
            if !names {
                continue;
            }
            let gated =
                (at.saturating_sub(12)..at).any(|i| lines[i].contains("feature = \"unlimited\""));
            assert!(
                gated,
                "{}:{} names the unbounded reader without the feature gate",
                file.display(),
                at + 1
            );
        }
    }
}

#[test]
fn the_defaults_and_the_untrusted_profile_are_bounded_and_refuse_a_text_over_the_limit() {
    assert_eq!(ReadLimits::default(), ReadLimits::untrusted());
    assert_eq!(LimitedMetainfo::default().limits(), ReadLimits::untrusted());
    let over = ReadLimits::UNTRUSTED_MAX_BYTES + 1;
    let big = format!(
        "<components><component><id>a</id><summary>{}</summary></component></components>",
        "x".repeat(over)
    );
    let err = LimitedMetainfo::default()
        .read_collection(&big)
        .unwrap_err();
    assert!(err.message.contains("limit"), "{err}");
}

/// A profile for foreign data cannot be turned limit-free from outside: no public field and no `Option` in the builders (the
/// compile-fail rows are the doc tests of `ReadLimits`). Whatever a consumer builds from the default keeps both limits.
#[test]
fn every_builder_of_the_profile_keeps_both_limits() {
    let built = ReadLimits::default()
        .with_max_bytes(10)
        .unwrap()
        .with_max_nodes(10)
        .unwrap()
        .with_max_foreign_depth(1);
    assert_eq!(built.max_bytes(), Some(10));
    assert_eq!(built.max_nodes(), Some(10));
}

/// Without the feature the setters only TIGHTEN: a value above the ceiling is refused with the value named (never cut silently); one
/// above by a single unit is refused too. A mutant that drops the check goes red here.
#[cfg(not(feature = "unlimited"))]
#[test]
fn a_setter_refuses_a_limit_above_the_ceiling_and_names_it() {
    let bytes = ReadLimits::default()
        .with_max_bytes(usize::MAX)
        .unwrap_err();
    assert_eq!(bytes.asked, u64::try_from(usize::MAX).unwrap_or(u64::MAX));
    assert_eq!(bytes.ceiling, ReadLimits::UNTRUSTED_MAX_BYTES as u64);
    assert!(bytes.to_string().contains("above the ceiling"), "{bytes}");
    assert!(
        ReadLimits::default()
            .with_max_bytes(ReadLimits::UNTRUSTED_MAX_BYTES + 1)
            .is_err()
    );
    assert!(
        ReadLimits::default()
            .with_max_bytes(ReadLimits::UNTRUSTED_MAX_BYTES)
            .is_ok()
    );
    assert!(ReadLimits::default().with_max_nodes(u32::MAX).is_err());
    assert!(
        ReadLimits::default()
            .with_max_nodes(ReadLimits::UNTRUSTED_MAX_NODES + 1)
            .is_err()
    );
    assert!(
        ReadLimits::default()
            .with_max_nodes(ReadLimits::UNTRUSTED_MAX_NODES)
            .is_ok()
    );
    // no builder path to an unbounded or above-ceiling profile: every Ok value keeps both limits within the ceiling
    let lowered = ReadLimits::default()
        .with_max_bytes(1_000)
        .unwrap()
        .with_max_nodes(50)
        .unwrap();
    assert_eq!(lowered.max_bytes(), Some(1_000));
    assert_eq!(lowered.max_nodes(), Some(50));
}

#[test]
fn the_limits_hold_the_measured_catalogs_with_room() {
    // Measured 25.12.2026 after unpacking: Flathub 51.6 MiB and about 1.9 million nodes, Fedora 30.4 MiB and about 1.2 million.
    let limits = ReadLimits::untrusted();
    let (bytes, nodes) = (limits.max_bytes().unwrap(), limits.max_nodes().unwrap());
    assert!(bytes >= 51 * 1024 * 1024 * 3 / 2, "{bytes}");
    assert!(nodes >= 1_900_000 * 3 / 2, "{nodes}");
    assert!(
        bytes <= 128 * 1024 * 1024,
        "far above the catalogs: lower it"
    );
    assert!(nodes <= 6_000_000, "far above the catalogs: lower it");
}
