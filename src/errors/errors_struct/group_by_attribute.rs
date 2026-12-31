use super::Errors;
use std::collections::HashMap;

impl Errors {
    /// Groups plain messages by attribute.
    pub fn group_by_attribute(&self) -> HashMap<String, Vec<String>> {
        self.to_hash()
    }
}
