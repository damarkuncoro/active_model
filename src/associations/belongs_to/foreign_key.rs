use super::BelongsTo;

impl<T, K> BelongsTo<T, K> {
    /// Returns the foreign key without resolving its target.
    pub fn foreign_key(&self) -> Option<&K> {
        self.foreign_key.as_ref()
    }
}
