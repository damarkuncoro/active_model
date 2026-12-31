use super::AttributeSet;
use crate::attributes::{AttributeOrigin, AttributeType};
use serde_json::Value;

impl AttributeSet {
    pub(super) fn set_current_value(
        &mut self,
        key: &str,
        attribute_type: &AttributeType,
        value: Value,
        origin: AttributeOrigin,
    ) {
        let typed = self.typed_value(attribute_type, &value);
        self.attributes
            .insert(key.to_owned(), typed.to_json_value());
        self.typed_attributes.insert(key.to_owned(), typed);
        self.origins.insert(key.to_owned(), origin);
    }
}
