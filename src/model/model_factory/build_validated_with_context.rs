use super::ModelFactory;
use crate::model::{ActiveModelApi, ModelBuildError};
use crate::validations::Validate;

impl<M: ActiveModelApi + Validate> ModelFactory<M> {
    /// Builds a model from factory defaults and validates it in a context.
    pub fn build_validated_with_context(
        &self,
        context: Option<&str>,
    ) -> Result<M, ModelBuildError> {
        self.builder().build_validated_with_context(context)
    }
}
