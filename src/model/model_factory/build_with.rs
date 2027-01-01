use super::ModelFactory;
use crate::attributes::AttributeError;
use crate::model::{ActiveModelApi, ActiveModelBuilder};
use serde_json::{Map, Value};

impl<M: ActiveModelApi> ModelFactory<M> {
    /// Builds a model after applying per-instance overrides to factory defaults.
    pub fn build_with(&self, overrides: &Map<String, Value>) -> Result<M, AttributeError> {
        ActiveModelBuilder::<M>::new()
            .assign_attributes(&self.attributes)
            .assign_attributes(overrides)
            .build()
    }
}
