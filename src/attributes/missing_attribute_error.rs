use std::fmt;

/// Returned when a required named attribute is absent from a model.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MissingAttributeError {
    attribute: String,
    model: String,
}

impl MissingAttributeError {
    pub fn new(attribute: impl Into<String>, model: impl Into<String>) -> Self {
        Self {
            attribute: attribute.into(),
            model: model.into(),
        }
    }

    pub fn attribute(&self) -> &str {
        &self.attribute
    }
    pub fn model(&self) -> &str {
        &self.model
    }
}

impl fmt::Display for MissingAttributeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "missing attribute `{}` for model `{}`",
            self.attribute, self.model
        )
    }
}

impl std::error::Error for MissingAttributeError {}
