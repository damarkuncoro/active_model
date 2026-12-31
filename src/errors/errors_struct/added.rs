use super::Errors;

impl Errors {
    /// Checks whether an error with the given kind exists for an attribute.
    pub fn added(&self, attribute: &str, kind: &str) -> bool {
        self.errors
            .iter()
            .any(|error| error.attribute == attribute && error.kind == kind)
    }
}
