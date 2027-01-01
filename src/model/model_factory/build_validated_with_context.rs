use super::ModelFactory;
use crate::model::{ActiveModelApi, ActiveModelBuilder, ModelBuildError};
use crate::validations::Validate;

impl<M: ActiveModelApi + Validate> ModelFactory<M> {
    /// Builds a model from factory defaults and validates it in a context.
    pub fn build_validated_with_context(
        &self,
        context: Option<&str>,
    ) -> Result<M, ModelBuildError> {
        ActiveModelBuilder::<M>::new()
            .assign_attributes(&self.attributes)
            .build_validated_with_context(context)
    }
}
