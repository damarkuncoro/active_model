use super::AssociationIndex;

impl<K, T> AssociationIndex<K, T> {
    /// Returns the number of indexed records.
    pub fn len(&self) -> usize {
        self.records.len()
    }
}
