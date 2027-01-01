use super::Errors;

impl Errors {
    /// Returns all rendered full messages, matching the Rails `to_a` alias.
    pub fn to_a(&self) -> Vec<String> {
        self.full_messages()
    }
}
