use crate::errors::Errors;
use std::ops::RangeBounds;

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
