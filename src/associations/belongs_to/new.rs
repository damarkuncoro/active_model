use super::BelongsTo;

impl<T, K> BelongsTo<T, K> {
    /// Creates a belongs-to reference from an optional foreign key.
    pub fn new(foreign_key: Option<K>) -> Self {
        Self {
            foreign_key,
            target: std::marker::PhantomData,
        }
    }
}
