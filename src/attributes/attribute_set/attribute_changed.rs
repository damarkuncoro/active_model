use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    /// Checks for an unsaved change, optionally matching its original and current values.
    pub fn attribute_changed(
        &self,
        attribute: &str,
        from: Option<&Value>,
        to: Option<&Value>,
    ) -> bool {
        self.attribute_change(attribute).is_some_and(|(old, new)| {
            from.is_none_or(|expected| old == *expected)
                && to.is_none_or(|expected| new == *expected)
        })
    }
}
