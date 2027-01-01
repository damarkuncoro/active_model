use super::ActiveModelBuilder;
use crate::model::ActiveModelApi;
use crate::validations::Validate;
use crate::ModelBuildError;

impl<M: ActiveModelApi + Validate> ActiveModelBuilder<M> {
    /// Builds the model and returns its validation errors if it is invalid.
    pub fn build_validated(self) -> Result<M, ModelBuildError> {
        self.build_validated_with_context(None)
    }
}
