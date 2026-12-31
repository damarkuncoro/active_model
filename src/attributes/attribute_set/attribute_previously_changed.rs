use super::AttributeSet;
use serde_json::Value;

impl AttributeSet {
    /// Checks whether the last applied change matches optional `from` and `to` values.
    pub fn attribute_previously_changed(
        &self,
        attribute: &str,
        from: Option<&Value>,
        to: Option<&Value>,
    ) -> bool {
        self.attribute_previous_change(attribute)
            .is_some_and(|(old, new)| {
                from.is_none_or(|expected| old == expected)
                    && to.is_none_or(|expected| new == expected)
            })
    }
}
