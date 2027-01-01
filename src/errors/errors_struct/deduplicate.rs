use super::Errors;

impl Errors {
    /// Removes repeated identical errors while preserving first-seen order.
    /// Returns the number of removed entries.
    pub fn deduplicate(&mut self) -> usize {
        let original_len = self.errors.len();
        let mut unique = Vec::with_capacity(original_len);
        for error in self.errors.drain(..) {
            if !unique.contains(&error) {
                unique.push(error);
            }
        }
        let removed = original_len - unique.len();
        self.errors = unique;
        removed
    }
}
