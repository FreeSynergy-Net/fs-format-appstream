//! The declaration shipped with the package is valid, is what the code claims, and hangs under a family of the graph.

use fs_format_appstream::{node, spec};
use fs_kernel_formats::Capability;

#[test]
fn the_shipped_declaration_reads_and_has_no_fault() {
    let s = spec().expect("the shipped data is valid");
    assert!(s.faults().is_empty(), "{:?}", s.faults());
    assert!(
        s.reads && !s.writes,
        "AppStream is read here, never written"
    );
    assert_eq!(s.families.len(), 1);
    assert!(s.open.is_open());
    assert_ne!(s.open_reason, "");
}

#[test]
fn the_node_claims_read_only_and_names_the_shared_mime_info_type() {
    let n = node().expect("the shipped data is valid");
    assert!(n.claims.contains(&Capability::Read));
    assert!(!n.claims.contains(&Capability::Write));
    assert_eq!(n.media_types.len(), 1);
    assert_eq!(n.key.as_str(), "fs-format-appstream");
}
