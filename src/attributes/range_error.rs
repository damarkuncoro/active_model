use std::fmt;

/// Returned when an integer value exceeds the supported storage range.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct RangeError {
    attribute: String,
    value: String,
    minimum: i64,
    maximum: i64,
}

impl RangeError {
    pub fn new(
        attribute: impl Into<String>,
        value: impl Into<String>,
        minimum: i64,
        maximum: i64,
    ) -> Self {
        Self {
            attribute: attribute.into(),
            value: value.into(),
            minimum,
            maximum,
        }
    }
    pub fn attribute(&self) -> &str {
        &self.attribute
    }
    pub fn value(&self) -> &str {
        &self.value
    }
    pub fn minimum(&self) -> i64 {
        self.minimum
    }
    pub fn maximum(&self) -> i64 {
        self.maximum
    }
}

impl fmt::Display for RangeError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(
            formatter,
            "value `{}` for attribute `{}` is out of range ({}..={})",
            self.value, self.attribute, self.minimum, self.maximum
        )
    }
}

impl std::error::Error for RangeError {}
