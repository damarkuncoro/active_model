use super::Errors;
use crate::error::Error;
use serde_json::Value;
use std::collections::HashMap;

impl Errors {
    /// Adds an error with structured metadata retained for `details()`.
    pub fn add_with_options(
        &mut self,
        attribute: impl Into<String>,
        kind: impl Into<String>,
        message: impl Into<String>,
        options: HashMap<String, Value>,
    ) {
        let mut error = Error::new(attribute, kind, message);
        error.options = options;
        self.errors.push(error);
    }
}
