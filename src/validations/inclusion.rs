use crate::errors::Errors;
use std::ops::RangeBounds;

pub fn validate_inclusion<T: PartialEq + std::fmt::Debug>(
    attribute: &str,
    value: &T,
    allowed: &[T],
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if !allowed.contains(value) {
        let msg = custom_message.unwrap_or("is not included in the list");
        errors.add(attribute, "inclusion", msg);
    }
}

pub fn validate_exclusion<T: PartialEq + std::fmt::Debug>(
    attribute: &str,
    value: &T,
    forbidden: &[T],
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if forbidden.contains(value) {
        let msg = custom_message.unwrap_or("is reserved");
        errors.add(attribute, "exclusion", msg);
    }
}

/// Resolves the accepted values from the model for each validation run.
pub fn validate_inclusion_with_model<M, T, F>(
    attribute: &str,
    model: &M,
    value: &T,
    allowed: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(&M) -> Vec<T>,
{
    let allowed = allowed(model);
    validate_inclusion(attribute, value, &allowed, errors, custom_message);
}

/// Resolves forbidden values from the model for each validation run.
pub fn validate_exclusion_with_model<M, T, F>(
    attribute: &str,
    model: &M,
    value: &T,
    forbidden: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(&M) -> Vec<T>,
{
    let forbidden = forbidden(model);
    validate_exclusion(attribute, value, &forbidden, errors, custom_message);
}

/// Validates inclusion in an inclusive or exclusive Rust range.
pub fn validate_inclusion_range<T, R>(
    attribute: &str,
    value: &T,
    range: &R,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialOrd + std::fmt::Debug,
    R: RangeBounds<T>,
{
    if !range.contains(value) {
        errors.add(
            attribute,
            "inclusion",
            custom_message.unwrap_or("is not included in the list"),
        );
    }
}

/// Validates exclusion from an inclusive or exclusive Rust range.
pub fn validate_exclusion_range<T, R>(
    attribute: &str,
    value: &T,
    range: &R,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialOrd + std::fmt::Debug,
    R: RangeBounds<T>,
{
    if range.contains(value) {
        errors.add(
            attribute,
            "exclusion",
            custom_message.unwrap_or("is reserved"),
        );
    }
}

/// Resolves a range from the model and validates inclusion.
pub fn validate_inclusion_range_with_model<M, T, R, F>(
    attribute: &str,
    model: &M,
    value: &T,
    range: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialOrd + std::fmt::Debug,
    R: RangeBounds<T>,
    F: FnOnce(&M) -> R,
{
    validate_inclusion_range(attribute, value, &range(model), errors, custom_message);
}

/// Resolves a range from the model and validates exclusion.
pub fn validate_exclusion_range_with_model<M, T, R, F>(
    attribute: &str,
    model: &M,
    value: &T,
    range: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialOrd + std::fmt::Debug,
    R: RangeBounds<T>,
    F: FnOnce(&M) -> R,
{
    validate_exclusion_range(attribute, value, &range(model), errors, custom_message);
}

/// Requires every submitted value to appear in the allowed set.
pub fn validate_inclusion_each<T: PartialEq + std::fmt::Debug>(
    attribute: &str,
    values: &[T],
    allowed: &[T],
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if values.iter().any(|value| !allowed.contains(value)) {
        errors.add(
            attribute,
            "inclusion",
            custom_message.unwrap_or("is not included in the list"),
        );
    }
}

/// Fails when any submitted value appears in the forbidden set.
pub fn validate_exclusion_any<T: PartialEq + std::fmt::Debug>(
    attribute: &str,
    values: &[T],
    forbidden: &[T],
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    if values.iter().any(|value| forbidden.contains(value)) {
        errors.add(
            attribute,
            "exclusion",
            custom_message.unwrap_or("is reserved"),
        );
    }
}

/// Resolves allowed values from the model and checks every submitted item.
pub fn validate_inclusion_each_with_model<M, T, F>(
    attribute: &str,
    model: &M,
    values: &[T],
    allowed: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(&M) -> Vec<T>,
{
    let allowed = allowed(model);
    validate_inclusion_each(attribute, values, &allowed, errors, custom_message);
}

/// Resolves forbidden values from the model and checks every submitted item.
pub fn validate_exclusion_any_with_model<M, T, F>(
    attribute: &str,
    model: &M,
    values: &[T],
    forbidden: F,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: PartialEq + std::fmt::Debug,
    F: FnOnce(&M) -> Vec<T>,
{
    let forbidden = forbidden(model);
    validate_exclusion_any(attribute, values, &forbidden, errors, custom_message);
}
