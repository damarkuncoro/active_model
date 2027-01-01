use super::ModelFactory;
use crate::model::{ActiveModelApi, ActiveModelBuilder, ModelBuildError};
use crate::validations::Validate;
use serde_json::{Map, Value};

impl<M: ActiveModelApi + Validate> ModelFactory<M> {
    /// Builds and validates a model after applying per-instance overrides.
    pub fn build_validated_with(
        &self,
        overrides: &Map<String, Value>,
    ) -> Result<M, ModelBuildError> {
        ActiveModelBuilder::<M>::new()
            .assign_attributes(&self.attributes)
            .assign_attributes(overrides)
            .build_validated()
    }
}
