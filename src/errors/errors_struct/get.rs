use super::Errors;
use crate::error::Error;

impl Errors {
    pub fn get(&self, attribute: &str) -> Vec<&Error> {
        self.errors
            .iter()
            .filter(|e| e.attribute == attribute)
            .collect()
    }
}
