use super::ActiveModelBuilder;
use crate::model::ActiveModelApi;
use crate::validations::Validate;
use crate::ModelBuildError;

impl<M: ActiveModelApi + Validate> ActiveModelBuilder<M> {
    /// Builds the model and validates it in the requested lifecycle context.
    pub fn build_validated_with_context(self, context: Option<&str>) -> Result<M, ModelBuildError> {
        let model = self.build().map_err(ModelBuildError::Attribute)?;
        let errors = model.errors_with_context(context);
        if errors.is_empty() {
            Ok(model)
        } else {
            Err(ModelBuildError::Validation(errors))
        }
    }
}
