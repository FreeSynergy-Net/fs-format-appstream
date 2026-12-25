//! The segment loop of the version order: a port of the libalpm/rpm loop with the `AppStream` changes described in `version_order`.
//!
//! Pattern: Strategy – the one comparison of two runs of segments (epoch, version, release), used by `VersionOrder`.

use std::cmp::Ordering;

/// A byte that separates segments (everything that is no letter, digit or `~`).
fn is_separator(b: u8) -> bool {
    !b.is_ascii_alphanumeric() && b != b'~'
}

fn skip_separators(s: &[u8], mut at: usize) -> usize {
    while at < s.len() && is_separator(s[at]) {
        at += 1;
    }
    at
}

/// What is left of `s` from `at`: nothing when only zeros follow directly (`1c0` is `1c`), else after the separators.
fn rest(s: &[u8], at: usize) -> &[u8] {
    let tail = s.get(at..).unwrap_or_default();
    if !tail.is_empty() && tail.iter().all(|&b| b == b'0') {
        return &[];
    }
    &s[skip_separators(s, at)..]
}

fn ordering(less: bool) -> Ordering {
    if less {
        Ordering::Less
    } else {
        Ordering::Greater
    }
}

/// One run of segments, the part of the order that is a port of the libalpm/rpm loop with the `AppStream` changes (see the module text).
#[allow(
    clippy::many_single_char_names,
    reason = "a port of the classic libalpm/rpm loop: the names a, b, i, j, x, y stay as in that loop so the two can be compared line by line"
)]
pub(crate) fn segments(a: &[u8], b: &[u8]) -> Ordering {
    if a == b {
        return Ordering::Equal;
    }
    let (mut i, mut j) = (0usize, 0usize);
    while i < a.len() && j < b.len() {
        let (i0, j0) = (i, j);
        i = skip_separators(a, i);
        j = skip_separators(b, j);
        let tilde_a = a.get(i) == Some(&b'~');
        let tilde_b = b.get(j) == Some(&b'~');
        if tilde_a || tilde_b {
            if !tilde_b {
                return Ordering::Less;
            }
            if !tilde_a {
                return Ordering::Greater;
            }
            i += 1;
            j += 1;
            continue;
        }
        if i >= a.len() || j >= b.len() {
            break;
        }
        if i - i0 != j - j0 {
            return ordering(i - i0 < j - j0);
        }
        if a[i0..i] != b[j0..j] {
            return ordering(a[i0..i] < b[j0..j]);
        }
        let numeric = a[i].is_ascii_digit();
        let (start_a, start_b) = (i, j);
        if numeric {
            while i < a.len() && a[i].is_ascii_digit() {
                i += 1;
            }
            while j < b.len() && b[j].is_ascii_digit() {
                j += 1;
            }
        } else {
            while i < a.len() && a[i].is_ascii_alphabetic() {
                i += 1;
            }
            while j < b.len() && b[j].is_ascii_alphabetic() {
                j += 1;
            }
        }
        let (mut x, mut y) = (&a[start_a..i], &b[start_b..j]);
        if y.is_empty() {
            // The other side has the other kind of segment: a letter segment is newer than a number.
            return if numeric {
                Ordering::Less
            } else {
                Ordering::Greater
            };
        }
        if numeric {
            while x.first() == Some(&b'0') {
                x = &x[1..];
            }
            while y.first() == Some(&b'0') {
                y = &y[1..];
            }
            if x.len() != y.len() {
                return ordering(x.len() < y.len());
            }
        }
        if x != y {
            if !numeric && (x.starts_with(y) || y.starts_with(x)) {
                let shorter = x.len().min(y.len());
                i = start_a + shorter;
                j = start_b + shorter;
                continue;
            }
            return ordering(x < y);
        }
    }
    let (rest_a, rest_b) = (rest(a, i), rest(b, j));
    match (rest_a.first(), rest_b.first()) {
        (None, Some(&c)) => {
            if c == b'~' {
                Ordering::Greater
            } else {
                Ordering::Less
            }
        }
        (Some(&c), None) => {
            if c == b'~' {
                Ordering::Less
            } else {
                Ordering::Greater
            }
        }
        (None, None) | (Some(_), Some(_)) => Ordering::Equal,
    }
}
