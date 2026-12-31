use super::Errors;
use crate::error::Error;

impl Errors {
    /// Removes and returns all errors for one attribute.
    pub fn delete(&mut self, attribute: &str) -> Vec<Error> {
        let mut deleted = Vec::new();
        let mut retained = Vec::with_capacity(self.errors.len());
        for error in self.errors.drain(..) {
            if error.attribute == attribute {
                deleted.push(error);
            } else {
                retained.push(error);
            }
        }
        self.errors = retained;
        deleted
    }
}
