use super::Error;
use crate::error::ErrorDetail;

impl Error {
    /// Returns the error kind and options in the structured detail form.
    pub fn detail(&self) -> ErrorDetail {
        ErrorDetail {
            error: self.kind.clone(),
            options: self.options.clone(),
        }
    }
}
