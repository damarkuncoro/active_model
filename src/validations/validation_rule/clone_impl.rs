use super::ValidationRule;

impl<T> Clone for ValidationRule<T> {
    fn clone(&self) -> Self {
        Self {
            attribute: self.attribute.clone(),
            contexts: self.contexts.clone(),
            except_contexts: self.except_contexts.clone(),
            conditions: self.conditions.clone(),
            unless_conditions: self.unless_conditions.clone(),
            value_state: self.value_state.clone(),
            value_display: self.value_display.clone(),
            options: self.options.clone(),
            catalog: self.catalog.clone(),
            model_key: self.model_key.clone(),
            validator: self.validator.clone(),
        }
    }
}
