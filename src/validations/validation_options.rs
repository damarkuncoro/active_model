/// Options shared by model validation rules.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationOptions {
    pub allow_nil: bool,
    pub allow_blank: bool,
    pub strict: bool,
    pub message: Option<String>,
    pub count: Option<String>,
    pub interpolations: std::collections::HashMap<String, String>,
}

/// State of the value selected by a rule's field accessor.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ValidationValueState {
    Nil,
    Blank,
    Present,
}

/// Typed failure returned by strict validation.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct StrictValidationError {
    pub attribute: String,
    pub kind: String,
    pub message: String,
}

impl std::fmt::Display for StrictValidationError {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: {}", self.attribute, self.message)
    }
}

impl std::error::Error for StrictValidationError {}
