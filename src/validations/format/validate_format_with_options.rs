use super::uses_line_anchors::uses_line_anchors;
use super::validate_with_regex_options::validate_with_regex_options;
use super::FormatOptions;
use crate::errors::Errors;

/// Validates using exactly one `with` or `without` regular expression.
pub fn validate_format_with_options(
    attribute: &str,
    value: &str,
    options: &FormatOptions,
    errors: &mut Errors,
) {
    match (&options.with, &options.without) {
        (Some(pattern), None) | (None, Some(pattern))
            if !options.multiline && uses_line_anchors(pattern) =>
        {
            errors.add(
                attribute,
                "format_configuration",
                "regex uses `^` or `$`; set `multiline: true` or use `\\A` and `\\z` string anchors",
            );
        }
        (Some(pattern), None) => validate_with_regex_options(
            attribute,
            value,
            pattern,
            true,
            options.multiline,
            errors,
            options.message.as_deref(),
        ),
        (None, Some(pattern)) => validate_with_regex_options(
            attribute,
            value,
            pattern,
            false,
            options.multiline,
            errors,
            options.message.as_deref(),
        ),
        _ => errors.add(
            attribute,
            "format_configuration",
            "exactly one of `with` or `without` must be configured",
        ),
    }
}
