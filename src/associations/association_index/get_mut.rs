use super::AssociationIndex;
use std::hash::Hash;

impl<K: Eq + Hash, T> AssociationIndex<K, T> {
    /// Finds a mutable record for an association key.
    pub fn get_mut(&mut self, key: &K) -> Option<&mut T> {
        self.records.get_mut(key)
    }
}
