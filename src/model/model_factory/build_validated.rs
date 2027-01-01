use super::ModelFactory;
use crate::model::{ActiveModelApi, ModelBuildError};
use crate::validations::Validate;

impl<M: ActiveModelApi + Validate> ModelFactory<M> {
    /// Builds a new model from factory defaults and validates it.
    pub fn build_validated(&self) -> Result<M, ModelBuildError> {
        self.builder().build_validated()
    }
}
