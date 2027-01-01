use super::Errors;

impl Errors {
    /// Checks whether an attribute contains an error with this exact message.
    pub fn added_message(&self, attribute: &str, message: &str) -> bool {
        self.errors
            .iter()
            .any(|error| error.attribute == attribute && error.message == message)
    }
}
