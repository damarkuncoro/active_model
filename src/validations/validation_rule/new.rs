use super::ValidationRule;
use crate::errors::Errors;
use crate::validations::ValidationOptions;
use std::sync::Arc;

impl<T> ValidationRule<T> {
    /// Creates a rule. Use `with_value_state` when allow_nil/allow_blank apply.
    pub fn new<F>(attribute: impl Into<String>, validator: F) -> Self
    where
        F: Fn(&T, &mut Errors) + Send + Sync + 'static,
    {
        Self {
            attribute: attribute.into(),
            contexts: Vec::new(),
            except_contexts: Vec::new(),
            conditions: Vec::new(),
            unless_conditions: Vec::new(),
            value_state: None,
            value_display: None,
            options: ValidationOptions::default(),
            catalog: None,
            model_key: None,
            validator: Arc::new(validator),
        }
    }
}
