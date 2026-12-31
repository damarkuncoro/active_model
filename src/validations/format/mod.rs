/// Configuration for a `with` or `without` format rule.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct FormatOptions {
    pub with: Option<String>,
    pub without: Option<String>,
    pub message: Option<String>,
    pub multiline: bool,
}

mod uses_line_anchors;
mod validate_format;
mod validate_format_pattern;
mod validate_format_with_model;
mod validate_format_with_options;
mod validate_format_without;
mod validate_with_regex_options;

pub use validate_format::validate_format;
pub use validate_format_with_model::validate_format_with_model;
pub use validate_format_with_options::validate_format_with_options;
pub use validate_format_without::validate_format_without;
