use super::Errors;
use serde_json::Value;
use std::collections::HashMap;

impl Errors {
    /// Checks whether an error matches a subset of structured options.
    pub fn added_with_options(
        &self,
        attribute: &str,
        kind: &str,
        options: &HashMap<String, Value>,
    ) -> bool {
        self.where_options(attribute, Some(kind), options)
            .into_iter()
            .next()
            .is_some()
    }
}
