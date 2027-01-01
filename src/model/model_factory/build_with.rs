use super::ModelFactory;
use crate::attributes::AttributeError;
use crate::model::ActiveModelApi;
use serde_json::{Map, Value};

impl<M: ActiveModelApi> ModelFactory<M> {
    /// Builds a model after applying per-instance overrides to factory defaults.
    pub fn build_with(&self, overrides: &Map<String, Value>) -> Result<M, AttributeError> {
        self.builder().assign_attributes(overrides).build()
    }
}
