use super::AttributeParameters;
use serde_json::{Map, Value};

impl AttributeParameters {
    /// Creates an untrusted parameter set. It cannot be mass-assigned yet.
    pub fn unpermitted(values: Map<String, Value>) -> Self {
        Self {
            values,
            permitted: false,
        }
    }
}
