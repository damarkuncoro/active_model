use super::AssociationIndex;

impl<K, T> AssociationIndex<K, T> {
    /// Checks whether the index contains no records.
    pub fn is_empty(&self) -> bool {
        self.records.is_empty()
    }
}
