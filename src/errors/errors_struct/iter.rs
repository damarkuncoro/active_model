use super::Errors;
use crate::error::Error;
use std::slice;

impl Errors {
    /// Iterates over validation errors in insertion order.
    pub fn iter(&self) -> slice::Iter<'_, Error> {
        self.errors.iter()
    }
}
