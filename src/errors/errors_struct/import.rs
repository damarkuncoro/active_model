use super::Errors;
use crate::errors::NestedError;

impl Errors {
    /// Imports another model's errors under a dotted attribute prefix.
    pub fn import(&mut self, prefix: impl Into<String>, nested: &Errors) {
        let prefix = prefix.into();
        self.errors.extend(
            nested
                .inner()
                .iter()
                .cloned()
                .map(|error| NestedError::new(&prefix, error).into_error()),
        );
    }
}
