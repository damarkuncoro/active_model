use super::ValidationSet;

impl<T> ValidationSet<T> {
    /// Removes all rules from the set.
    pub fn clear(&mut self) {
        self.rules.clear();
    }
}
