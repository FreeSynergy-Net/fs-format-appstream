//! Pattern: Adapter (port) – the one trait of this crate, the way in for every consumer.

use crate::{Collection, Component, ReadError};

/// Pattern: Adapter (port) – the one way to read `AppStream` XML; the first adapter is a `roxmltree` reader, a later one may
/// stand on the crate `appstream` once a released version can do what our files need. Consumers hold only this trait.
///
/// Exchanging the reader for the crate `appstream` later is only an exchange of the adapter; consumers keep this trait.
///
/// A reader keeps no state and returns only what the crate documents as read (see the crate docs: other elements and some
/// attributes are not delivered). A component that cannot be read at all becomes an entry of `Collection::errors`, the rest
/// of the file is still returned; smaller problems are named in `Component::warnings`. A reader only reads: it verifies no
/// checksum or signature and sets no size limit.
pub trait Metainfo {
    /// Reads a collection (`<components>` with many `<component>`).
    ///
    /// # Errors
    /// `ReadError` when the text is not XML or has no `<components>` root; a broken single component is NOT an error here,
    /// it is listed in `Collection::errors`.
    fn read_collection(&self, xml: &str) -> Result<Collection, ReadError>;

    /// Reads one metainfo file whose root is a single `<component>`.
    ///
    /// # Errors
    /// `ReadError` when the text is not XML, has no `<component>` root or the component cannot be read.
    fn read_component(&self, xml: &str) -> Result<Component, ReadError>;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{ComponentError, ComponentKind};

    /// A fake reader: proves the trait is object safe and that a consumer needs only the port.
    struct Fake;

    impl Metainfo for Fake {
        fn read_collection(&self, xml: &str) -> Result<Collection, ReadError> {
            if xml.is_empty() {
                return Err(ReadError::new("empty"));
            }
            let mut c = Collection::new();
            c.components
                .push(Component::new("org.example.A", ComponentKind::Service));
            c.errors.push(ComponentError::new(1, None, "broken"));
            Ok(c)
        }

        fn read_component(&self, xml: &str) -> Result<Component, ReadError> {
            self.read_collection(xml)?
                .components
                .pop()
                .ok_or_else(|| ReadError::new("none"))
        }
    }

    fn consumer(reader: &dyn Metainfo) -> usize {
        reader
            .read_collection("x")
            .map_or(0, |c| c.components.len() + c.errors.len())
    }

    #[test]
    fn port_is_usable_as_trait_object() {
        assert_eq!(consumer(&Fake), 2);
        assert!(Fake.read_collection("").is_err());
        assert_eq!(
            Fake.read_component("x").unwrap().kind,
            ComponentKind::Service
        );
    }
}
