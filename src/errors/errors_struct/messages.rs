use super::Errors;
use std::collections::HashMap;

impl Errors {
    /// Returns plain validation messages grouped by attribute.
    pub fn messages(&self) -> HashMap<String, Vec<String>> {
        self.to_hash()
    }
}
