//! Error collection for model validation.

mod errors_struct;
mod nested_error;

pub use errors_struct::Errors;
pub use nested_error::NestedError;
