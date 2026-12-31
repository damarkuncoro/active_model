use super::{HasLength, LengthOptions};
use crate::errors::Errors;

/// Validates a length using Rails-style `minimum`, `maximum`, `is`, and range options.
pub fn validate_length_with_options<T: HasLength>(
    attribute: &str,
    value: &T,
    options: &LengthOptions,
    errors: &mut Errors,
) {
    if (options.allow_nil && value.is_nil())
        || (options.allow_blank == Some(true) && value.is_blank())
    {
        return;
    }
    let (minimum, maximum) = if let Some(range) = &options.in_range {
        (Some(*range.start()), Some(*range.end()))
    } else if options.exclusive_range.is_some() {
        (None, None)
    } else {
        let minimum = if options.allow_blank == Some(false)
            && options.minimum.is_none()
            && options.exact.is_none()
        {
            Some(1)
        } else {
            options.minimum
        };
        (minimum, options.maximum)
    };
    if options.exact.is_none()
        && minimum.is_none()
        && maximum.is_none()
        && options.exclusive_range.is_none()
    {
        errors.add(
            attribute,
            "length_configuration",
            "a length constraint is required",
        );
    }
    let len = value.length();
    if let Some(range) = &options.exclusive_range {
        if !range.contains(&len) {
            if len < range.start {
                errors.add(
                    attribute,
                    "too_short",
                    options
                        .too_short
                        .as_deref()
                        .unwrap_or("is too short (minimum is %{count} characters)")
                        .replace("%{count}", &range.start.to_string()),
                );
            } else {
                errors.add(
                    attribute,
                    "too_long",
                    options
                        .too_long
                        .as_deref()
                        .unwrap_or("is too long (maximum is %{count} characters)")
                        .replace("%{count}", &range.end.saturating_sub(1).to_string()),
                );
            }
        }
    }
    if let Some(exact) = options.exact {
        if len != exact {
            errors.add(
                attribute,
                "wrong_length",
                options
                    .wrong_length
                    .as_deref()
                    .unwrap_or("is the wrong length (should be %{count} characters)")
                    .replace("%{count}", &exact.to_string()),
            );
        }
    }
    if let Some(minimum) = minimum {
        if len < minimum {
            errors.add(
                attribute,
                "too_short",
                options
                    .too_short
                    .as_deref()
                    .unwrap_or("is too short (minimum is %{count} characters)")
                    .replace("%{count}", &minimum.to_string()),
            );
        }
    }
    if let Some(maximum) = maximum {
        if len > maximum {
            errors.add(
                attribute,
                "too_long",
                options
                    .too_long
                    .as_deref()
                    .unwrap_or("is too long (maximum is %{count} characters)")
                    .replace("%{count}", &maximum.to_string()),
            );
        }
    }
}
