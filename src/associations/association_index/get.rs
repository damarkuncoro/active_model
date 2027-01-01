use super::AssociationIndex;
use std::hash::Hash;

impl<K: Eq + Hash, T> AssociationIndex<K, T> {
    /// Finds a record for an association key.
    pub fn get(&self, key: &K) -> Option<&T> {
        self.records.get(key)
    }
}
