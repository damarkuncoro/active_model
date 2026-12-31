use crate::attributes::AttributeError;
use serde_json::{Map, Value};

/// Named parameters that must be explicitly permitted before mass assignment.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeParameters {
    values: Map<String, Value>,
    permitted: bool,
}

/// Failure raised when unpermitted or invalid parameters are assigned.
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeAssignmentError {
    ForbiddenAttributes,
    InvalidAttribute(AttributeError),
}

mod assign_parameters;
mod display;
mod error_impl;
mod is_permitted;
mod permit;
mod unpermitted;
mod values;

pub use assign_parameters::assign_parameters;
