//! A single model validation error.

mod error_struct;
mod error_detail;
mod full_message_with_attribute;

pub use error_struct::Error;
pub use error_detail::ErrorDetail;
