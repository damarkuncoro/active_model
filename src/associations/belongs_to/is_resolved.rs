use super::BelongsTo;
use crate::associations::AssociationIndex;
use std::hash::Hash;

impl<T, K: Eq + Hash> BelongsTo<T, K> {
    /// Checks whether the foreign key points to a record in the supplied index.
    pub fn is_resolved(&self, index: &AssociationIndex<K, T>) -> bool {
        self.resolve(index).is_some()
    }
}
