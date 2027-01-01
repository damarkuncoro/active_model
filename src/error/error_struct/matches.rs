use super::Error;
use serde_json::Value;
use std::collections::HashMap;

impl Error {
    /// Checks an error against an attribute, optional kind, and option subset.
    pub fn matches(
        &self,
        attribute: &str,
        kind: Option<&str>,
        options: &HashMap<String, Value>,
    ) -> bool {
        self.attribute == attribute
            && kind.is_none_or(|kind| self.kind == kind)
            && options
                .iter()
                .all(|(name, value)| self.options.get(name) == Some(value))
    }
}
