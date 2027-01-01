use super::BelongsTo;
use crate::associations::AssociationIndex;
use std::hash::Hash;

impl<T, K: Eq + Hash> BelongsTo<T, K> {
    /// Resolves the target from an application-provided index.
    pub fn resolve<'a>(&self, index: &'a AssociationIndex<K, T>) -> Option<&'a T> {
        self.foreign_key.as_ref().and_then(|key| index.get(key))
    }
}
