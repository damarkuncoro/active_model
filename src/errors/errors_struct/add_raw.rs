use super::Errors;
use crate::error::Error;

impl Errors {
    pub fn add_raw(&mut self, error: Error) {
        self.errors.push(error);
    }
}
