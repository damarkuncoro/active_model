use super::HasMany;

impl<T, K: PartialEq> HasMany<T, K> {
    /// Removes the first matching child key.
    pub fn remove_key(&mut self, key: &K) -> bool {
        let Some(index) = self.keys.iter().position(|candidate| candidate == key) else {
            return false;
        };
        self.keys.remove(index);
        true
    }
}
