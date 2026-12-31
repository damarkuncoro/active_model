use super::Errors;
use crate::error::Error;

impl Errors {
    /// Removes errors matching one attribute and kind, retaining other errors.
    pub fn delete_kind(&mut self, attribute: &str, kind: &str) -> Vec<Error> {
        let mut deleted = Vec::new();
        let mut retained = Vec::with_capacity(self.errors.len());
        for error in self.errors.drain(..) {
            if error.attribute == attribute && error.kind == kind {
                deleted.push(error);
            } else {
                retained.push(error);
            }
        }
        self.errors = retained;
        deleted
    }
}
