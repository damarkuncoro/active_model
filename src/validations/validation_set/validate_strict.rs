use super::ValidationSet;
use crate::errors::Errors;
use crate::validations::StrictValidationError;

impl<T> ValidationSet<T> {
    /// Runs rules and returns immediately when a rule marked strict fails.
    pub fn validate_strict(
        &self,
        model: &T,
        context: Option<&str>,
        errors: &mut Errors,
    ) -> Result<(), StrictValidationError> {
        for rule in &self.rules {
            if let Some(error) = rule.run(model, context, errors) {
                return Err(error);
            }
        }
        Ok(())
    }
}
