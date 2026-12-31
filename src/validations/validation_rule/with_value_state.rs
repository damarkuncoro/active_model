use super::ValidationRule;
use crate::errors::Errors;
use crate::validations::ValidationValueState;
use std::sync::Arc;

impl<T> ValidationRule<T> {
    /// Creates a rule with a field accessor for shared nil/blank options.
    pub fn with_value_state<S, V>(
        attribute: impl Into<String>,
        state: S,
        display: V,
        validator: impl Fn(&T, &mut Errors) + Send + Sync + 'static,
    ) -> Self
    where
        S: Fn(&T) -> ValidationValueState + Send + Sync + 'static,
        V: Fn(&T) -> String + Send + Sync + 'static,
    {
        let mut rule = Self::new(attribute, validator);
        rule.value_state = Some(Arc::new(state));
        rule.value_display = Some(Arc::new(display));
        rule
    }
}
