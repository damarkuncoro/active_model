use super::Error;

impl Error {
    pub fn new(
        attribute: impl Into<String>,
        kind: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            attribute: attribute.into(),
            kind: kind.into(),
            message: message.into(),
            options: std::collections::HashMap::new(),
        }
    }
}
