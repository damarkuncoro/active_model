use super::AssociationIndex;

impl<K, T> AssociationIndex<K, T> {
    /// Creates an empty lookup index.
    pub fn new() -> Self {
        Self::default()
    }
}
