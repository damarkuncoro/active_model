use crate::errors::Errors;
use regex::Regex;

/// Configuration for a `with` or `without` format rule.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormatOptions {
    pub with: Option<String>,
    pub without: Option<String>,
    pub message: Option<String>,
    pub multiline: bool,
}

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

fn uses_line_anchors(pattern: &str) -> bool {
    pattern.starts_with('^') || (pattern.ends_with('$') && !pattern.ends_with("\\$"))
}

fn validate_with_regex_options(
    attribute: &str,
    value: &str,
    pattern: &str,
    should_match: bool,
    multiline: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    match regex::RegexBuilder::new(pattern)
        .multi_line(multiline)
        .build()
    {
        Ok(regex) if regex.is_match(value) != should_match => {
            errors.add(attribute, "invalid", custom_message.unwrap_or("is invalid"));
        }
        Ok(_) => {}
        Err(error) => errors.add(
            attribute,
            "format_configuration",
            format!("invalid regular expression: {error}"),
        ),
    }
}

pub fn validate_format(
    attribute: &str,
    value: &str,
    pattern: &str,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    match Regex::new(pattern) {
        Ok(re) if !re.is_match(value) => {
            let msg = custom_message.unwrap_or("is invalid");
            errors.add(attribute, "invalid", msg);
        }
        Ok(_) => {}
        Err(error) => errors.add(
            attribute,
            "format_configuration",
            format!("invalid regular expression: {error}"),
        ),
    }
}

/// Validates that a string does not match a regular expression (`without`).
pub fn validate_format_without(
    attribute: &str,
    value: &str,
    pattern: &str,
    errors: &mut Errors,
    custom_message: Option<&str>,
) {
    match Regex::new(pattern) {
        Ok(re) if re.is_match(value) => {
            errors.add(attribute, "invalid", custom_message.unwrap_or("is invalid"))
        }
        Ok(_) => {}
        Err(error) => errors.add(
            attribute,
            "format_configuration",
            format!("invalid regular expression: {error}"),
        ),
    }
}

/// Resolves the regex from the model each time this format rule runs.
pub fn validate_format_with_model<M, F>(
    attribute: &str,
    model: &M,
    value: &str,
    pattern: F,
    without: bool,
    errors: &mut Errors,
    custom_message: Option<&str>,
) where
    F: FnOnce(&M) -> String,
{
    let pattern = pattern(model);
    if without {
        validate_format_without(attribute, value, &pattern, errors, custom_message);
    } else {
        validate_format(attribute, value, &pattern, errors, custom_message);
    }
}
