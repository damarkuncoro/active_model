use super::AttributeSet;
use crate::attributes::{AttributeDefinition, AttributeOrigin, AttributeType};
use serde_json::Value;

impl AttributeSet {
    pub(super) fn save_definition(
        &mut self,
        key: String,
        attribute_type: AttributeType,
        value: Value,
        before_type_cast: Value,
        origin: AttributeOrigin,
    ) {
        let typed = self.typed_value(&attribute_type, &value);
        let value = typed.to_json_value();
        self.definitions.insert(
            key.clone(),
            AttributeDefinition::new(attribute_type.clone(), Some(value.clone())),
        );
        self.attributes.insert(key.clone(), value.clone());
        self.original_attributes.insert(key.clone(), value);
        self.before_type_cast
            .insert(key.clone(), before_type_cast.clone());
        self.original_before_type_cast
            .insert(key.clone(), before_type_cast);
        self.typed_attributes.insert(key.clone(), typed.clone());
        self.original_typed_attributes.insert(key.clone(), typed);
        self.origins.insert(key.clone(), origin);
        self.original_origins.insert(key, origin);
    }
}
