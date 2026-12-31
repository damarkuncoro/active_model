use crate::attributes::{AttributeAccess, AttributeError};
use serde_json::{Map, Value};

/// ActiveModel::API-style initializer for default-constructible attribute models.
pub trait ActiveModelApi: AttributeAccess + Default {
    /// Creates a model and mass-assigns an optional JSON attribute map.
    fn from_attributes(attributes: Option<&Map<String, Value>>) -> Result<Self, AttributeError> {
        let mut model = Self::default();
        if let Some(attributes) = attributes {
            model.assign_attributes(attributes)?;
        }
        Ok(model)
    }
}

impl<T: AttributeAccess + Default> ActiveModelApi for T {}
