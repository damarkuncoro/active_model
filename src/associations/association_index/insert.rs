use super::AssociationIndex;
use std::hash::Hash;

impl<K: Eq + Hash, T> AssociationIndex<K, T> {
    /// Inserts a record and returns any record previously stored at the key.
    pub fn insert(&mut self, key: K, record: T) -> Option<T> {
        self.records.insert(key, record)
    }
}
