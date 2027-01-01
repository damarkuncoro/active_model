use super::ValidationRule;
use crate::validations::ModelValidator;

impl<T> ValidationRule<T> {
    /// Creates a rule from a reusable model-level validator object.
    pub fn with_validator<V>(attribute: impl Into<String>, validator: V) -> Self
    where
        V: ModelValidator<T> + 'static,
    {
        Self::new(attribute, move |model, errors| {
            validator.validate(model, errors)
        })
    }
}
