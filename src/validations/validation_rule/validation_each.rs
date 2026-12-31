use super::ValidationRule;
use crate::errors::Errors;
use std::sync::Arc;

/// Builds one reusable rule for every named attribute, like Rails `validates_each`.
pub fn validation_each<T, I, S, F>(attributes: I, validator: F) -> Vec<ValidationRule<T>>
where
    I: IntoIterator<Item = S>,
    S: Into<String>,
    F: Fn(&T, &str, &mut Errors) + Send + Sync + 'static,
{
    let validator = Arc::new(validator);
    attributes
        .into_iter()
        .map(|attribute| {
            let attribute = attribute.into();
            let callback = validator.clone();
            let rule_attribute = attribute.clone();
            ValidationRule::new(attribute, move |model, errors| {
                callback(model, &rule_attribute, errors);
            })
        })
        .collect()
}
