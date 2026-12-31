use crate::attributes::{
    assign_parameters, AttributeAccess, AttributeAssignmentError, AttributeError,
    AttributeParameters,
};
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

    /// Creates a model from strong parameters and rejects an unpermitted set.
    fn from_parameters(parameters: &AttributeParameters) -> Result<Self, AttributeAssignmentError> {
        let mut model = Self::default();
        assign_parameters(&mut model, parameters)?;
        Ok(model)
    }
}

impl<T: AttributeAccess + Default> ActiveModelApi for T {}
