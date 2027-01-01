use super::HasMany;
use crate::associations::AssociationIndex;
use std::hash::Hash;

impl<T, K: Eq + Hash> HasMany<T, K> {
    /// Returns stored child keys that do not resolve in the supplied index.
    pub fn missing_keys<'a>(&'a self, index: &AssociationIndex<K, T>) -> Vec<&'a K> {
        self.keys
            .iter()
            .filter(|key| index.get(key).is_none())
            .collect()
    }
}
