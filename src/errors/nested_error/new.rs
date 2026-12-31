use super::NestedError;
use crate::error::Error;

impl NestedError {
    pub fn new(prefix: impl Into<String>, error: Error) -> Self {
        Self {
            prefix: prefix.into(),
            error,
        }
    }
}
