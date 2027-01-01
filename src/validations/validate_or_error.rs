use super::{Validate, ValidationError};

/// Returns success for a valid model or a typed error containing all failures.
pub fn validate_or_error(model: &impl Validate) -> Result<(), ValidationError> {
    let errors = model.errors();
    if errors.is_empty() {
        Ok(())
    } else {
        Err(ValidationError::new(errors))
    }
}
