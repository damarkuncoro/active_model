use super::HasMany;
use crate::associations::AssociationIndex;
use std::hash::Hash;

impl<T, K: Clone + Eq + Hash> HasMany<T, K> {
    /// Sets the caller-defined inverse key on each resolved child.
    ///
    /// Returns child keys that were not present in the supplied index.
    pub fn sync_inverse<P: Clone>(
        &self,
        index: &mut AssociationIndex<K, T>,
        parent_key: P,
        mut set_inverse: impl FnMut(&mut T, P),
    ) -> Vec<K> {
        let mut missing = Vec::new();
        for key in &self.keys {
            if let Some(child) = index.get_mut(key) {
                set_inverse(child, parent_key.clone());
            } else {
                missing.push(key.clone());
            }
        }
        missing
    }
}
