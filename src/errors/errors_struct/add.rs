use super::Errors;
use crate::error::Error;

impl Errors {
    pub fn add(
        &mut self,
        attribute: impl Into<String>,
        kind: impl Into<String>,
        message: impl Into<String>,
    ) {
        self.errors.push(Error::new(attribute, kind, message));
    }
}
