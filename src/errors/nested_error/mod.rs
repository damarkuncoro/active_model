use crate::error::Error;

/// An error imported from a nested model, with its attribute path qualified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedError {
    prefix: String,
    error: Error,
}

mod into_error;
mod new;
