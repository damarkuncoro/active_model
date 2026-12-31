use super::Errors;

impl Errors {
    /// Returns plain messages for one attribute.
    pub fn messages_for(&self, attribute: &str) -> Vec<String> {
        self.on(attribute)
    }
}
