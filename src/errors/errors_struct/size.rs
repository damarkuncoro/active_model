use super::Errors;

impl Errors {
    /// Returns the number of stored validation errors, like Rails `size`.
    pub fn size(&self) -> usize {
        self.len()
    }
}
