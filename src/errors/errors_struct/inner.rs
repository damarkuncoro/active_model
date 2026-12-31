use super::Errors;
use crate::error::Error;

impl Errors {
    pub fn inner(&self) -> &[Error] {
        &self.errors
    }
}
