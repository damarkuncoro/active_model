use super::Errors;
use crate::error::Error;
use serde_json::Value;
use std::collections::HashMap;

impl Errors {
    /// Finds errors matching attribute, optional kind, and a subset of options.
    pub fn where_options(
        &self,
        attribute: &str,
        kind: Option<&str>,
        options: &HashMap<String, Value>,
    ) -> Vec<&Error> {
        self.errors
            .iter()
            .filter(|error| {
                error.attribute == attribute
                    && kind.is_none_or(|kind| error.kind == kind)
                    && options
                        .iter()
                        .all(|(name, value)| error.options.get(name) == Some(value))
            })
            .collect()
    }
}
