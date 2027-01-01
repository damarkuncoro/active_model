use super::Errors;
use serde_json::Value;
use std::collections::HashMap;

impl Errors {
    /// Checks for an exact attribute, kind, and option match.
    pub fn strictly_added_with_options(
        &self,
        attribute: &str,
        kind: &str,
        options: &HashMap<String, Value>,
    ) -> bool {
        self.errors
            .iter()
            .any(|error| error.strict_matches(attribute, kind, options))
    }
}
