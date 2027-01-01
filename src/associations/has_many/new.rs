use super::HasMany;

impl<T, K> HasMany<T, K> {
    /// Creates a has-many reference from association keys.
    pub fn new(keys: Vec<K>) -> Self {
        Self {
            keys,
            target: std::marker::PhantomData,
        }
    }
}
