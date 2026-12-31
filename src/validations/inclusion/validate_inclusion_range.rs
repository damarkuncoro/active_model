use crate::errors::Errors;
use std::ops::RangeBounds;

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
