use super::AssociationIndex;
use std::hash::Hash;

impl<K: Eq + Hash, T> AssociationIndex<K, T> {
    /// Checks whether a record exists for an association key.
    pub fn contains_key(&self, key: &K) -> bool {
        self.records.contains_key(key)
    }
}
