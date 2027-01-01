use super::HasMany;
use crate::associations::AssociationIndex;
use std::hash::Hash;

impl<T, K: Eq + Hash> HasMany<T, K> {
    /// Resolves stored keys in order; missing targets are returned as `None`.
    pub fn resolve<'a>(&self, index: &'a AssociationIndex<K, T>) -> Vec<Option<&'a T>> {
        self.keys.iter().map(|key| index.get(key)).collect()
    }
}
