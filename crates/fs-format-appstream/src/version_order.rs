//! `VersionOrder`: the total order of `AppStream` release versions (`as_vercmp` of libappstream), not the order of rpm.
//!
//! Pattern: Value object – a version text that is checked once and then compared; `Ord` is the order of `appstreamcli vercmp`.
//!
//! The order is NOT rpmvercmp: a longer separator run is newer, the separator bytes themselves are compared, a letter segment is newer than a
//! number, `~` is older than everything (even the end), a trailing `-release` makes a version newer than the same version without one, and
//! a letter segment that is the start of the other is stepped over (`1.a.1` is newer than `1.ac.1`, but `1a` is older than `1ac`).
//! The rules were taken from the behaviour of `appstreamcli vercmp` (libappstream 1.x) and are held by `tests/version_order.rs`, whose
//! table was written by that tool; the table is DATA of the test, the tool is not needed to run it.
//!
//! Only the versions the order is proven for are accepted: ASCII, an optional `digits:` epoch, segments of letters and digits split by single
//! separators of `. - _ + ~ ^` (at most one `-`), no separator at the start or the end, and no capital letter directly followed by `0`.
//! Everything else is refused with [`VersionOrderError`], never ordered by guess.

use std::cmp::Ordering;
use std::fmt;

use crate::version_segments::segments;

/// Why a text is not a version this crate can order.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[non_exhaustive]
pub enum VersionOrderError {
    /// Nothing typed.
    Empty,
    /// A byte outside ASCII letters, digits and the separators `. - _ + ~ ^` (and one `:` after the epoch).
    BadByte,
    /// A separator at the start or the end, two separators in a row, or more than one `-`.
    BadSeparator,
    /// The epoch before `:` is empty or not digits.
    BadEpoch,
    /// A capital letter directly followed by `0` (an order that is not proven).
    NotProven,
}

impl fmt::Display for VersionOrderError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Empty => "the version is empty",
            Self::BadByte => "the version has a byte that is not a letter, a digit or a separator",
            Self::BadSeparator => "the version has a separator at the start or the end, two in a row, or more than one `-`",
            Self::BadEpoch => "the epoch before `:` is not digits",
            Self::NotProven => "a capital letter directly followed by 0 is not ordered",
        })
    }
}

impl std::error::Error for VersionOrderError {}

/// A checked `AppStream` version, ordered as `appstreamcli vercmp` orders it.
///
/// Equality is "neither is older": `1.0` equals `1.00` (leading zeros) though the texts differ. There is no `Hash` for that reason.
#[derive(Clone, Debug)]
pub struct VersionOrder {
    text: String,
    epoch_end: usize,
    release_start: Option<usize>,
}

impl VersionOrder {
    /// Check a version text.
    ///
    /// # Errors
    /// [`VersionOrderError`] when the text is outside the proven set.
    pub fn parse(text: &str) -> Result<Self, VersionOrderError> {
        if text.is_empty() {
            return Err(VersionOrderError::Empty);
        }
        let bytes = text.as_bytes();
        let (epoch_end, body_start) = match bytes.iter().position(|&b| b == b':') {
            Some(at) => {
                if at == 0 || !bytes[..at].iter().all(u8::is_ascii_digit) {
                    return Err(VersionOrderError::BadEpoch);
                }
                (at, at + 1)
            }
            None => (0, 0),
        };
        let body = &bytes[body_start..];
        if body.is_empty() {
            return Err(VersionOrderError::Empty);
        }
        let mut dashes = 0usize;
        let mut previous_separator = true; // a separator at the start is refused the same way
        for (k, &b) in body.iter().enumerate() {
            if b.is_ascii_alphanumeric() {
                previous_separator = false;
                if b == b'0' && k > 0 && body[k - 1].is_ascii_uppercase() {
                    return Err(VersionOrderError::NotProven);
                }
            } else if matches!(b, b'.' | b'-' | b'_' | b'+' | b'~' | b'^') {
                if previous_separator {
                    return Err(VersionOrderError::BadSeparator);
                }
                previous_separator = true;
                if b == b'-' {
                    dashes += 1;
                }
            } else if b.is_ascii() {
                return Err(if b == b':' {
                    VersionOrderError::BadEpoch
                } else {
                    VersionOrderError::BadByte
                });
            } else {
                return Err(VersionOrderError::BadByte);
            }
        }
        if previous_separator || dashes > 1 {
            return Err(VersionOrderError::BadSeparator);
        }
        let release_start = body
            .iter()
            .position(|&b| b == b'-')
            .map(|d| body_start + d + 1);
        Ok(Self {
            text: text.to_owned(),
            epoch_end,
            release_start,
        })
    }

    /// The text as it was given.
    #[must_use]
    pub fn as_str(&self) -> &str {
        &self.text
    }

    fn epoch(&self) -> &[u8] {
        if self.epoch_end == 0 {
            b"0"
        } else {
            &self.text.as_bytes()[..self.epoch_end]
        }
    }

    fn version(&self) -> &[u8] {
        let start = if self.epoch_end == 0 {
            0
        } else {
            self.epoch_end + 1
        };
        let end = self.release_start.map_or(self.text.len(), |r| r - 1);
        &self.text.as_bytes()[start..end]
    }

    fn release(&self) -> Option<&[u8]> {
        self.release_start.map(|r| &self.text.as_bytes()[r..])
    }
}

impl fmt::Display for VersionOrder {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.text)
    }
}

impl PartialEq for VersionOrder {
    fn eq(&self, other: &Self) -> bool {
        self.cmp(other) == Ordering::Equal
    }
}

impl Eq for VersionOrder {}

impl PartialOrd for VersionOrder {
    fn partial_cmp(&self, other: &Self) -> Option<Ordering> {
        Some(self.cmp(other))
    }
}

impl Ord for VersionOrder {
    fn cmp(&self, other: &Self) -> Ordering {
        if self.text == other.text {
            return Ordering::Equal;
        }
        segments(self.epoch(), other.epoch())
            .then_with(|| segments(self.version(), other.version()))
            .then_with(|| match (self.release(), other.release()) {
                (None, None) => Ordering::Equal,
                (None, Some(_)) => Ordering::Less,
                (Some(_), None) => Ordering::Greater,
                (Some(a), Some(b)) => segments(a, b),
            })
    }
}
