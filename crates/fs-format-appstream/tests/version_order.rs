//! The order of `AppStream` versions equals the order of `appstreamcli vercmp` (libappstream 1.1.3) on every pair of the table, which that
//! tool wrote (`tests/data/version-order.tsv`); and the order is a total order (antisymmetric, transitive) on the versions of the table.

use std::cmp::Ordering;
use std::fmt::Write;

use fs_format_appstream::{VersionOrder, VersionOrderError};

const TABLE: &str = include_str!("data/version-order.tsv");

fn rows() -> Vec<(&'static str, &'static str, Ordering)> {
    TABLE
        .lines()
        .filter(|l| !l.starts_with('#') && !l.is_empty())
        .map(|l| {
            let mut p = l.split('\t');
            let (a, b, o) = (p.next().unwrap(), p.next().unwrap(), p.next().unwrap());
            let o = match o {
                "<" => Ordering::Less,
                ">" => Ordering::Greater,
                "=" => Ordering::Equal,
                other => panic!("bad row sign {other}"),
            };
            (a, b, o)
        })
        .collect()
}

fn v(text: &str) -> VersionOrder {
    VersionOrder::parse(text).unwrap_or_else(|e| panic!("{text:?} should parse: {e}"))
}

#[test]
fn every_pair_of_the_table_is_ordered_as_the_tool_orders_it() {
    let all = rows();
    assert!(all.len() > 2000, "the table is whole: {}", all.len());
    let mut refused = Vec::new();
    for (a, b, want) in all {
        let (Ok(x), Ok(y)) = (VersionOrder::parse(a), VersionOrder::parse(b)) else {
            refused.push((a, b));
            continue;
        };
        assert_eq!(x.cmp(&y), want, "{a:?} against {b:?}");
        assert_eq!(y.cmp(&x), want.reverse(), "{b:?} against {a:?}");
    }
    // The table is written inside the proven set: no pair is refused.
    assert!(refused.is_empty(), "refused: {refused:?}");
}

#[test]
fn the_order_is_total_on_the_versions_of_the_table() {
    let mut texts: Vec<&str> = rows().into_iter().flat_map(|(a, b, _)| [a, b]).collect();
    texts.sort_unstable();
    texts.dedup();
    let versions: Vec<VersionOrder> = texts
        .iter()
        .filter_map(|t| VersionOrder::parse(t).ok())
        .collect();
    let sample: Vec<&VersionOrder> = versions.iter().step_by(7).collect();
    for a in &sample {
        for b in &sample {
            assert_eq!(a.cmp(b), b.cmp(a).reverse(), "{a} {b}");
            for c in &sample {
                if a <= b && b <= c {
                    assert!(a <= c, "not transitive: {a} {b} {c}");
                }
            }
        }
    }
}

#[test]
fn it_differs_from_rpm_where_the_docs_say_so() {
    assert!(v("1.0") < v("1.0a"), "a letter at the end is newer");
    assert!(v("1.0~rc1") < v("1.0"), "tilde is older than the end");
    assert!(v("1.0") < v("1.0-1"), "a release makes it newer");
    assert!(v("1.0-rc1") > v("1.0"));
    assert!(v("1") < v("a"), "a letter segment is newer than a number");
    assert!(v("1.0") < v("1:0.5"), "an epoch beats the rest");
    assert!(v("1.2.10") > v("1.2.9"));
    assert_eq!(v("1.0"), v("1.00"));
    assert_eq!(v("1c"), v("1c0"));
}

#[test]
fn what_is_not_proven_is_refused_not_guessed() {
    assert_eq!(
        VersionOrder::parse("").unwrap_err(),
        VersionOrderError::Empty
    );
    assert_eq!(
        VersionOrder::parse("1.0.").unwrap_err(),
        VersionOrderError::BadSeparator
    );
    assert_eq!(
        VersionOrder::parse(".1").unwrap_err(),
        VersionOrderError::BadSeparator
    );
    assert_eq!(
        VersionOrder::parse("1..0").unwrap_err(),
        VersionOrderError::BadSeparator
    );
    assert_eq!(
        VersionOrder::parse("1-2-3").unwrap_err(),
        VersionOrderError::BadSeparator
    );
    assert_eq!(
        VersionOrder::parse("a:1").unwrap_err(),
        VersionOrderError::BadEpoch
    );
    assert_eq!(
        VersionOrder::parse(":1").unwrap_err(),
        VersionOrderError::BadEpoch
    );
    assert_eq!(
        VersionOrder::parse("1 0").unwrap_err(),
        VersionOrderError::BadByte
    );
    assert_eq!(
        VersionOrder::parse("1.ä").unwrap_err(),
        VersionOrderError::BadByte
    );
    assert_eq!(
        VersionOrder::parse("1.A0").unwrap_err(),
        VersionOrderError::NotProven
    );
    assert_eq!(
        VersionOrder::parse("0:").unwrap_err(),
        VersionOrderError::Empty
    );
}

/// A small deterministic generator (xorshift), so the property test needs no extra crate and gives the same versions every run.
struct Rng(u64);

impl Rng {
    fn next(&mut self) -> u64 {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        self.0
    }

    fn pick(&mut self, n: usize) -> usize {
        usize::try_from(self.next() % u64::try_from(n).unwrap()).unwrap()
    }
}

/// A random version of the accepted grammar: an optional epoch, one to four segments of one to three letters or digits, single separators
/// of `. _ + ~ ^`, at most one `-`; the capital letter followed by `0` is left out because the parser refuses it.
fn random_version(rng: &mut Rng) -> String {
    const SEGMENT: &[u8] = b"0123456789abcAB";
    let mut text = String::new();
    if rng.pick(4) == 0 {
        write!(text, "{}:", rng.pick(3)).expect("writing to a String cannot fail");
    }
    let mut dash = false;
    for k in 0..=rng.pick(4) {
        if k > 0 {
            let mut sep = b".._+~^-"[rng.pick(7)];
            if sep == b'-' {
                if dash {
                    sep = b'.';
                }
                dash = true;
            }
            text.push(char::from(sep));
        }
        for _ in 0..=rng.pick(3) {
            let c = SEGMENT[rng.pick(SEGMENT.len())];
            if c == b'0' && text.as_bytes().last().is_some_and(u8::is_ascii_uppercase) {
                text.push('1');
            } else {
                text.push(char::from(c));
            }
        }
    }
    text
}

#[test]
fn random_versions_of_the_grammar_keep_the_order_total() {
    let mut rng = Rng(0x2412_2026_0000_0001);
    let mut versions: Vec<VersionOrder> = Vec::new();
    while versions.len() < 70 {
        let text = random_version(&mut rng);
        versions.push(
            VersionOrder::parse(&text)
                .unwrap_or_else(|e| panic!("{text:?} is in the grammar: {e}")),
        );
    }
    for a in &versions {
        assert_eq!(a.cmp(a), Ordering::Equal, "{a} equals itself");
        for b in &versions {
            assert_eq!(a.cmp(b), b.cmp(a).reverse(), "antisymmetry: {a} {b}");
            assert_eq!(a == b, a.cmp(b) == Ordering::Equal, "Eq iff Equal: {a} {b}");
            assert_eq!(a.partial_cmp(b), Some(a.cmp(b)));
            for c in &versions {
                if a <= b && b <= c {
                    assert!(a <= c, "transitivity: {a} {b} {c}");
                }
            }
        }
    }
}
