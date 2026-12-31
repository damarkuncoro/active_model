use super::{NumericalValue, NumericalityOptions};
use crate::errors::Errors;
use crate::validations::numericality::validate_numericality;
use std::fmt::Display;

/// Applies numeric boundaries plus integer and parity checks.
pub fn validate_numericality_with_options<T>(
    attribute: &str,
    value: T,
    options: NumericalityOptions<T>,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    T: NumericalValue + PartialOrd + Display,
{
    if options.odd && options.even {
        errors.add(
            attribute,
            "numericality_configuration",
            "odd and even cannot both be required",
        );
        return;
    }

    if !value.is_finite_value() {
        errors.add(
            attribute,
            "not_a_number",
            custom_message.unwrap_or("is not a number"),
        );
        return;
    }
    if options.only_integer && !value.is_integer_value() {
        errors.add(
            attribute,
            "not_an_integer",
            custom_message.unwrap_or("must be an integer"),
        );
        return;
    }

    validate_numericality(
        attribute,
        value,
        options.greater_than,
        options.greater_than_or_equal_to,
        options.equal_to,
        options.less_than,
        options.less_than_or_equal_to,
        errors,
        custom_message,
    );

    if let Some(other) = options.other_than {
        if value == other {
            errors.add(
                attribute,
                "other_than",
                custom_message
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("must be other than {other}")),
            );
        }
    }
    if let Some((minimum, maximum)) = options.in_range {
        if value < minimum || value > maximum {
            errors.add(
                attribute,
                "in",
                custom_message
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("must be in {minimum}..{maximum}")),
            );
        }
    }
    if let Some((minimum, maximum)) = options.exclusive_range {
        if value <= minimum || value >= maximum {
            errors.add(
                attribute,
                "in",
                custom_message
                    .map(str::to_owned)
                    .unwrap_or_else(|| format!("must be in {minimum}...{maximum}")),
            );
        }
    }

    if options.odd || options.even {
        match value.parity() {
            Some(is_odd) if is_odd == options.odd => {}
            Some(_) => errors.add(
                attribute,
                if options.odd { "odd" } else { "even" },
                custom_message.unwrap_or(if options.odd {
                    "must be odd"
                } else {
                    "must be even"
                }),
            ),
            None => errors.add(
                attribute,
                "not_an_integer",
                custom_message.unwrap_or("must be an integer"),
            ),
        }
    }
}
