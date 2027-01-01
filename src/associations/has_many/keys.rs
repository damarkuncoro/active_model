use super::HasMany;

impl<T, K> HasMany<T, K> {
    /// Returns the child keys in their stored order.
    pub fn keys(&self) -> &[K] {
        &self.keys
    }
}
