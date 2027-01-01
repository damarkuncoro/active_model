use super::BelongsTo;

impl<T, K> BelongsTo<T, K> {
    /// Replaces or clears the foreign key.
    pub fn set_foreign_key(&mut self, foreign_key: Option<K>) {
        self.foreign_key = foreign_key;
    }
}
