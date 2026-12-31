use super::ComparisonOptions;
use crate::errors::Errors;
use std::cmp::Ordering;
use std::fmt::Display;

/// Validates a value against any supplied comparison constraints.
///
/// Incomparable values, such as a floating-point NaN, produce an invalid
/// comparison error instead of silently passing.
pub fn validate_comparison<T: PartialOrd + Display>(
    attribute: &str,
    value: &T,
    options: ComparisonOptions<'_, T>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    let mut configured = false;
    let mut check = |kind: &str, target: &T, valid: fn(Ordering) -> bool| {
        configured = true;
        match value.partial_cmp(target) {
            Some(ordering) if valid(ordering) => {}
            Some(_) => {
                let operation = match kind {
                    "greater_than" => "greater than",
                    "greater_than_or_equal_to" => "greater than or equal to",
                    "equal_to" => "equal to",
                    "less_than" => "less than",
                    "less_than_or_equal_to" => "less than or equal to",
                    "other_than" => "other than",
                    _ => unreachable!("comparison kind is selected internally"),
                };
                let message = custom_message
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("must be {operation} {target}"));
                errors.add(attribute, kind, message);
            }
            None => errors.add(attribute, "comparison", "can't be compared"),
        }
    };

    if let Some(target) = options.greater_than {
        check("greater_than", target, |order| order == Ordering::Greater);
    }
    if let Some(target) = options.greater_than_or_equal_to {
        check("greater_than_or_equal_to", target, |order| {
            order != Ordering::Less
        });
    }
    if let Some(target) = options.equal_to {
        check("equal_to", target, |order| order == Ordering::Equal);
    }
    if let Some(target) = options.less_than {
        check("less_than", target, |order| order == Ordering::Less);
    }
    if let Some(target) = options.less_than_or_equal_to {
        check("less_than_or_equal_to", target, |order| {
            order != Ordering::Greater
        });
    }
    if let Some(target) = options.other_than {
        check("other_than", target, |order| order != Ordering::Equal);
    }

    if !configured {
        errors.add(
            attribute,
            "comparison_configuration",
            "at least one comparison option is required",
        );
    }
}
