//! Pattern: Value Object – what a reader may accept, as data. The caller names the limits; the crate holds the defaults as named
//! values in this one place (nothing is hidden in the reader).

use std::fmt;

use crate::{Collection, Component, Metainfo, ReadError, reader};

/// A limit asked for is above the ceiling of the profile for foreign data: refused, never cut silently.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
pub struct LimitAboveCeiling {
    /// Which limit (`bytes` or `nodes`).
    pub what: &'static str,
    /// The value asked for.
    pub asked: u64,
    /// The ceiling it may not pass.
    pub ceiling: u64,
}

impl fmt::Display for LimitAboveCeiling {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            f,
            "the {} limit {} is above the ceiling of {}",
            self.what, self.asked, self.ceiling
        )
    }
}

impl std::error::Error for LimitAboveCeiling {}

/// Limits for reading text that does not come from us (a distribution catalog, a downloaded file).
///
/// [`ReadLimits::default`] IS the profile for foreign data ([`ReadLimits::untrusted`]): data from outside is bounded unless the caller says
/// otherwise BY NAME ([`ReadLimits::unlimited`], the reader [`crate::UnlimitedMetainfo`]).
///
/// The fields are private on purpose: outside code cannot write `None` (no limit) into a profile for foreign data. The only way to a
/// limit-free value is the constructor `ReadLimits::unlimited`, behind the Cargo feature `unlimited`; the `with_*` methods take a number,
/// never an `Option`. Both claims are compile-fail rows:
///
/// ```compile_fail
/// let mut limits = fs_format_appstream::ReadLimits::untrusted();
/// limits.max_bytes = None;
/// ```
///
/// ```compile_fail
/// let _ = fs_format_appstream::ReadLimits::untrusted().with_max_bytes(None);
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[non_exhaustive]
#[allow(
    clippy::struct_field_names,
    reason = "the field names are the names of the getters and of the documented limits (max_bytes, max_nodes, max_foreign_depth)"
)]
pub struct ReadLimits {
    /// The most bytes of XML text accepted; `None` = no limit (only from the feature-gated `unlimited`).
    pub(crate) max_bytes: Option<usize>,
    /// The most XML nodes accepted (elements, texts, comments); `None` = no limit (only from the feature-gated `unlimited`).
    pub(crate) max_nodes: Option<u32>,
    /// How deep inside an unknown element the reader keeps children ([`crate::Foreign`]); deeper children are dropped and
    /// named in the component's `warnings`.
    pub(crate) max_foreign_depth: u32,
}

impl ReadLimits {
    /// Bytes accepted by the profile for foreign data: 96 MiB. Measured on the two real catalogs on 25.12.2026 (the text after
    /// unpacking): Flathub 51.6 MiB, Fedora 30.4 MiB; the limit is about twice the largest, so a growing catalog still reads. Memory:
    /// reading the Flathub catalog (release build, one thread) peaked at about 344 MiB resident, about 6.7 times the text; at this
    /// limit that is roughly 640 MiB if it grows linearly (not measured at the limit). The limit bounds the work, it does not make the
    /// read cheap: a host with less than that memory reads foreign catalogs with a lower limit set by `with_max_bytes`.
    pub const UNTRUSTED_MAX_BYTES: usize = 96 * 1024 * 1024;
    /// Nodes accepted by the profile for foreign data: 4 million. Measured the same day (elements and texts): Flathub about 1.9
    /// million, Fedora about 1.2 million; again about twice the largest.
    pub const UNTRUSTED_MAX_NODES: u32 = 4_000_000;
    /// Default depth kept inside an unknown element.
    pub const DEFAULT_FOREIGN_DEPTH: u32 = 16;

    /// The profile for data from outside: byte and node limits set.
    #[must_use]
    pub const fn untrusted() -> Self {
        Self {
            max_bytes: Some(Self::UNTRUSTED_MAX_BYTES),
            max_nodes: Some(Self::UNTRUSTED_MAX_NODES),
            max_foreign_depth: Self::DEFAULT_FOREIGN_DEPTH,
        }
    }

    /// No byte and no node limit: only for text the caller has already bounded or that is ours. Only behind the Cargo feature
    /// `unlimited` (off by default): nobody gets it without switching it on by name.
    #[cfg(feature = "unlimited")]
    #[must_use]
    pub const fn unlimited() -> Self {
        Self {
            max_bytes: None,
            max_nodes: None,
            max_foreign_depth: Self::DEFAULT_FOREIGN_DEPTH,
        }
    }

    /// The most bytes of XML text accepted; `None` only for the feature-gated `unlimited` profile.
    #[must_use]
    pub const fn max_bytes(&self) -> Option<usize> {
        self.max_bytes
    }

    /// The most XML nodes accepted; `None` only for the feature-gated `unlimited` profile.
    #[must_use]
    pub const fn max_nodes(&self) -> Option<u32> {
        self.max_nodes
    }

    /// How deep inside an unknown element children are kept.
    #[must_use]
    pub const fn max_foreign_depth(&self) -> u32 {
        self.max_foreign_depth
    }

    /// The same limits with another byte limit. A number: there is no way to say "none" here, and a value above
    /// [`ReadLimits::UNTRUSTED_MAX_BYTES`] is REFUSED (a setting may only tighten, never raise past the ceiling, never silently cut).
    /// With the Cargo feature `unlimited` the ceiling does not apply.
    ///
    /// # Errors
    /// [`LimitAboveCeiling`] naming the value asked for and the ceiling.
    pub const fn with_max_bytes(mut self, max: usize) -> Result<Self, LimitAboveCeiling> {
        if !cfg!(feature = "unlimited") && max > Self::UNTRUSTED_MAX_BYTES {
            return Err(LimitAboveCeiling {
                what: "bytes",
                asked: max as u64,
                ceiling: Self::UNTRUSTED_MAX_BYTES as u64,
            });
        }
        self.max_bytes = Some(max);
        Ok(self)
    }

    /// The same limits with another node limit. A number, refused above [`ReadLimits::UNTRUSTED_MAX_NODES`] like the byte limit; with
    /// the Cargo feature `unlimited` the ceiling does not apply.
    ///
    /// # Errors
    /// [`LimitAboveCeiling`] naming the value asked for and the ceiling.
    pub const fn with_max_nodes(mut self, max: u32) -> Result<Self, LimitAboveCeiling> {
        if !cfg!(feature = "unlimited") && max > Self::UNTRUSTED_MAX_NODES {
            return Err(LimitAboveCeiling {
                what: "nodes",
                asked: max as u64,
                ceiling: Self::UNTRUSTED_MAX_NODES as u64,
            });
        }
        self.max_nodes = Some(max);
        Ok(self)
    }

    /// The same limits with another depth kept inside an unknown element.
    #[must_use]
    pub const fn with_max_foreign_depth(mut self, depth: u32) -> Self {
        self.max_foreign_depth = depth;
        self
    }
}

impl Default for ReadLimits {
    /// The profile for data from outside: a default must not be the unbounded one.
    fn default() -> Self {
        Self::untrusted()
    }
}

/// Pattern: Adapter – the `roxmltree` reader with [`ReadLimits`]: refuses text over the limits before or while parsing. A file with a
/// DOCTYPE is refused as with every reader of this crate.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct LimitedMetainfo {
    limits: ReadLimits,
}

impl Default for LimitedMetainfo {
    /// The reader with the limits for foreign data.
    fn default() -> Self {
        Self::new(ReadLimits::default())
    }
}

impl LimitedMetainfo {
    /// A reader that keeps these limits.
    #[must_use]
    pub const fn new(limits: ReadLimits) -> Self {
        Self { limits }
    }

    /// The limits this reader keeps.
    #[must_use]
    pub const fn limits(&self) -> ReadLimits {
        self.limits
    }
}

impl Metainfo for LimitedMetainfo {
    fn read_collection(&self, xml: &str) -> Result<Collection, ReadError> {
        reader::read_collection(xml, &self.limits)
    }

    fn read_component(&self, xml: &str) -> Result<Component, ReadError> {
        reader::read_component(xml, &self.limits)
    }
}
