use crate::errors::Errors;

pub(super) fn validate_with_regex_options(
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
