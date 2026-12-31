use super::AttributeTypeRegistry;
use crate::attributes::AttributeError;
use serde_json::Value;

impl AttributeTypeRegistry {
    pub(crate) fn cast(
        &self,
        type_name: &str,
        attribute: &str,
        value: Value,
    ) -> Result<Value, AttributeError> {
        let cast = self
            .types
            .get(type_name)
            .ok_or_else(|| AttributeError::UnknownType {
                type_name: type_name.to_owned(),
            })?;
        cast(value).map_err(|message| AttributeError::CustomCast {
            attribute: attribute.to_owned(),
            type_name: type_name.to_owned(),
            message,
        })
    }
}
