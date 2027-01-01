use super::Errors;
use std::collections::HashMap;

impl Errors {
    /// Groups rendered full messages by attribute.
    pub fn to_hash_with_full_messages(&self) -> HashMap<String, Vec<String>> {
        let mut messages: HashMap<String, Vec<String>> = HashMap::new();
        for error in &self.errors {
            messages
                .entry(error.attribute.clone())
                .or_default()
                .push(error.full_message());
        }
        messages
    }
}
