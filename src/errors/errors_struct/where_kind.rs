use super::Errors;
use crate::error::Error;

impl Errors {
    /// Returns errors matching both an attribute and an error kind.
    pub fn where_kind(&self, attribute: &str, kind: &str) -> Vec<&Error> {
        self.errors
            .iter()
            .filter(|error| error.attribute == attribute && error.kind == kind)
            .collect()
    }
}
