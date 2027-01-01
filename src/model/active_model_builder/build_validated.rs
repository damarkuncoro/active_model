use super::ActiveModelBuilder;
use crate::model::ActiveModelApi;
use crate::validations::Validate;
use crate::ModelBuildError;

impl<M: ActiveModelApi + Validate> ActiveModelBuilder<M> {
    /// Builds the model and returns its validation errors if it is invalid.
    pub fn build_validated(self) -> Result<M, ModelBuildError> {
        let model = self.build().map_err(ModelBuildError::Attribute)?;
        let errors = model.errors();
        if errors.is_empty() {
            Ok(model)
        } else {
            Err(ModelBuildError::Validation(errors))
        }
    }
}
