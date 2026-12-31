use super::Errors;
use crate::error::Error;

impl Errors {
    /// Returns full messages for one attribute.
    pub fn full_messages_for(&self, attribute: &str) -> Vec<String> {
        self.errors
            .iter()
            .filter(|error| error.attribute == attribute)
            .map(Error::full_message)
            .collect()
    }
}
