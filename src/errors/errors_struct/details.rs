use super::Errors;
use crate::error::ErrorDetail;
use std::collections::HashMap;

impl Errors {
    /// Returns error kinds and their options grouped by attribute.
    pub fn details(&self) -> HashMap<String, Vec<ErrorDetail>> {
        let mut details: HashMap<String, Vec<ErrorDetail>> = HashMap::new();
        for error in &self.errors {
            details
                .entry(error.attribute.clone())
                .or_default()
                .push(ErrorDetail {
                    error: error.kind.clone(),
                    options: error.options.clone(),
                });
        }
        details
    }
}
