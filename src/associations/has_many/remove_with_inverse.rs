use super::HasMany;
use crate::associations::AssociationIndex;
use std::hash::Hash;

impl<T, K: Eq + Hash + PartialEq> HasMany<T, K> {
    /// Removes a child key and clears its caller-defined inverse when the child exists.
    pub fn remove_with_inverse(
        &mut self,
        key: &K,
        index: &mut AssociationIndex<K, T>,
        clear_inverse: impl FnOnce(&mut T),
    ) -> bool {
        if !self.keys.contains(key) {
            return false;
        }
        if let Some(child) = index.get_mut(key) {
            clear_inverse(child);
        }
        self.remove_key(key)
    }
}
