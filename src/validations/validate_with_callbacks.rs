use crate::callbacks::Callbacks;
use crate::errors::Errors;
use crate::validations::Validate;

/// Runs model validation with its before/after validation hooks.
pub trait ValidateWithCallbacks: Validate + Callbacks {
    fn validate_with_callbacks(&mut self, context: Option<&str>) -> Errors {
        self.before_validation();
        let normalization_errors = self.normalize_attributes().err();
        let mut errors = self.errors_with_context(context);
        if let Some(normalization_errors) = normalization_errors {
            for error in normalization_errors {
                errors.add("base", "normalization", error.to_string());
            }
        }
        self.after_validation(&mut errors);
        errors
    }
}

impl<T> ValidateWithCallbacks for T where T: Validate + Callbacks {}
