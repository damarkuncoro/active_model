use super::ModelFactory;
use crate::model::{ActiveModelApi, ActiveModelBuilder, ModelBuildError};
use crate::validations::Validate;

impl<M: ActiveModelApi + Validate> ModelFactory<M> {
    /// Builds a new model from factory defaults and validates it.
    pub fn build_validated(&self) -> Result<M, ModelBuildError> {
        ActiveModelBuilder::<M>::new()
            .assign_attributes(&self.attributes)
            .build_validated()
    }
}
