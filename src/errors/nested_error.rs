use crate::error::Error;

/// An error imported from a nested model, with its attribute path qualified.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct NestedError {
    prefix: String,
    error: Error,
}

impl NestedError {
    pub fn new(prefix: impl Into<String>, error: Error) -> Self {
        Self {
            prefix: prefix.into(),
            error,
        }
    }

    pub fn into_error(self) -> Error {
        let attribute = if self.error.attribute == "base" {
            self.prefix
        } else {
            format!("{}.{}", self.prefix, self.error.attribute)
        };
        let mut error = Error::new(attribute, self.error.kind, self.error.message);
        error.options = self.error.options;
        error
    }
}
