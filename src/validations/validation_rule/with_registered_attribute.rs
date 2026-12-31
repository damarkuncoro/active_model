use super::ValidationRule;
use crate::attributes::AttributeAccess;
use crate::errors::Errors;
use crate::validations::ValidationValueState;

impl<T: AttributeAccess> ValidationRule<T> {
    pub fn with_registered_attribute<F>(attribute: impl Into<String>, validator: F) -> Self
    where
        F: Fn(&T, &mut Errors) + Send + Sync + 'static,
    {
        let attribute = attribute.into();
        let state_key = attribute.clone();
        let display_key = attribute.clone();
        Self::with_value_state(
            attribute,
            move |model| match model.attribute_set().get(&state_key) {
                None | Some(serde_json::Value::Null) => ValidationValueState::Nil,
                Some(serde_json::Value::String(value)) if value.trim().is_empty() => {
                    ValidationValueState::Blank
                }
                Some(serde_json::Value::Bool(false)) => ValidationValueState::Blank,
                Some(serde_json::Value::Array(values)) if values.is_empty() => {
                    ValidationValueState::Blank
                }
                Some(serde_json::Value::Object(values)) if values.is_empty() => {
                    ValidationValueState::Blank
                }
                Some(_) => ValidationValueState::Present,
            },
            move |model| {
                model
                    .attribute_set()
                    .get(&display_key)
                    .map(|value| match value {
                        serde_json::Value::String(value) => value.clone(),
                        other => other.to_string(),
                    })
                    .unwrap_or_default()
            },
            validator,
        )
    }
}
