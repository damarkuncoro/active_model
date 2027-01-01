use super::{Validate, ValidationError};

/// Returns a typed validation error when context-specific validation fails.
pub fn validate_or_error_with_context(
    model: &impl Validate,
    context: Option<&str>,
) -> Result<(), ValidationError> {
    let errors = model.errors_with_context(context);
    if errors.is_empty() {
        Ok(())
    } else {
        Err(ValidationError::new(errors))
    }
}
