use super::{
    validate_numeric_string::validate_numeric_string,
    validate_with_options::validate_numericality_with_options, NumericalityOptions,
};
use crate::attributes::AttributeAccess;
use crate::errors::Errors;
use serde_json::Value;

/// Validates a model attribute using its raw pre-cast input when available.
pub fn validate_attribute_numericality(
    model: &impl AttributeAccess,
    attribute: &str,
    options: NumericalityOptions<f64>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let value = model
        .attribute_set()
        .attribute_before_type_cast(attribute)
        .or_else(|| model.read_attribute(attribute));

    match value {
        Some(Value::String(raw)) => {
            validate_numeric_string(attribute, raw, options, errors, custom_message)
        }
        Some(Value::Number(number)) => match number.as_f64() {
            Some(number) => validate_numericality_with_options(
                attribute,
                number,
                options,
                errors,
                custom_message,
            ),
            None => errors.add(
                attribute,
                "not_a_number",
                custom_message.unwrap_or("is not a number"),
            ),
        },
        Some(_) | None => errors.add(
            attribute,
            "not_a_number",
            custom_message.unwrap_or("is not a number"),
        ),
    }
}
