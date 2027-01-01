use super::HasMany;

impl<T, K: PartialEq> HasMany<T, K> {
    /// Adds a child key if it is not already present.
    pub fn add_key(&mut self, key: K) -> bool {
        if self.keys.contains(&key) {
            false
        } else {
            self.keys.push(key);
            true
        }
    }
}
