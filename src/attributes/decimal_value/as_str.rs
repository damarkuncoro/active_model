use super::DecimalValue;

impl DecimalValue {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}
