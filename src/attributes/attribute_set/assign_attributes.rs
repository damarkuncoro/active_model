use super::AttributeSet;
use crate::attributes::AttributeError;
use serde_json::Value;

impl AttributeSet {
    /// Assigns several registered attributes atomically.
    ///
    /// No values are changed if any attribute is unknown or fails casting.
    pub fn assign_attributes(
        &mut self,
        values: &serde_json::Map<String, Value>,
    ) -> Result<(), AttributeError> {
        let mut candidate = self.clone();
        for (key, value) in values {
            candidate.assign(key, value.clone())?;
        }
        *self = candidate;
        Ok(())
    }
}
