use super::AssociationIndex;
use std::hash::Hash;

impl<K: Eq + Hash, T> AssociationIndex<K, T> {
    /// Removes and returns the record for an association key.
    pub fn remove(&mut self, key: &K) -> Option<T> {
        self.records.remove(key)
    }
}
