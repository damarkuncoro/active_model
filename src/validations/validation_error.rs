use crate::errors::Errors;
use std::fmt;

/// Returned when a model fails a validation check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ValidationError {
    errors: Errors,
}

impl ValidationError {
    pub fn new(errors: Errors) -> Self {
        Self { errors }
    }

    pub fn errors(&self) -> &Errors {
        &self.errors
    }

    pub fn into_errors(self) -> Errors {
        self.errors
    }
}

impl fmt::Display for ValidationError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "validation failed: {}",
            self.errors.full_messages().join(", ")
        )
    }
}

impl std::error::Error for ValidationError {}
