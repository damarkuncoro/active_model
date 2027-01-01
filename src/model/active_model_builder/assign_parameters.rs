use super::ActiveModelBuilder;
use crate::attributes::{AttributeAssignmentError, AttributeParameters};

impl<M> ActiveModelBuilder<M> {
    /// Adds parameters only after their keys have been explicitly permitted.
    pub fn assign_parameters(
        self,
        parameters: &AttributeParameters,
    ) -> Result<Self, AttributeAssignmentError> {
        if !parameters.is_permitted() {
            return Err(AttributeAssignmentError::ForbiddenAttributes);
        }
        Ok(self.assign_attributes(parameters.values()))
    }
}
