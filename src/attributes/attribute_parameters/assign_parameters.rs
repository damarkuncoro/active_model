use super::{AttributeAssignmentError, AttributeParameters};
use crate::attributes::AttributeAccess;

/// Assigns a parameter set only after its keys have been explicitly permitted.
pub fn assign_parameters<T: AttributeAccess>(
    model: &mut T,
    parameters: &AttributeParameters,
) -> Result<(), AttributeAssignmentError> {
    if !parameters.is_permitted() {
        return Err(AttributeAssignmentError::ForbiddenAttributes);
    }
    model
        .assign_attributes(parameters.values())
        .map_err(AttributeAssignmentError::InvalidAttribute)
}
