use super::NestedError;
use crate::error::Error;

impl NestedError {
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
