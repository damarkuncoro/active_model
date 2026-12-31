use super::{
    cast_numeric_string::cast_numeric_string, is_integer_string::is_integer_string,
    validate_with_options::validate_numericality_with_options, NumericalityOptions,
};
use crate::errors::Errors;

/// Validates a string after numeric casting, reporting invalid input distinctly.
pub fn validate_numeric_string(
    attribute: &str,
    value: &str,
    options: NumericalityOptions<f64>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if options.only_numeric {
        errors.add(
            attribute,
            "not_a_number",
            custom_message.unwrap_or("is not a number"),
        );
        return;
    }
    if options.only_integer && !is_integer_string(value) {
        errors.add(
            attribute,
            "not_an_integer",
            custom_message.unwrap_or("must be an integer"),
        );
        return;
    }
    match cast_numeric_string(value) {
        Some(number) => {
            validate_numericality_with_options(attribute, number, options, errors, custom_message)
        }
        None => errors.add(
            attribute,
            "not_a_number",
            custom_message.unwrap_or("is not a number"),
        ),
    }
}
