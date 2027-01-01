//! Errors returned while constructing and validating a model.

mod display;
mod error_trait;

use crate::attributes::AttributeError;
use crate::errors::Errors;

/// Failure produced by [`ActiveModelBuilder`](crate::ActiveModelBuilder).
#[derive(Debug, Clone, PartialEq)]
pub enum ModelBuildError {
    /// An attribute name or value failed schema assignment.
    Attribute(AttributeError),
    /// Assignment succeeded, but model validation failed.
    Validation(Errors),
}
