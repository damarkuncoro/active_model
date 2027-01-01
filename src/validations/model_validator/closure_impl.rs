use super::ModelValidator;
use crate::errors::Errors;

impl<T, F> ModelValidator<T> for F
where
    F: Fn(&T, &mut Errors) + Send + Sync,
{
    fn validate(&self, model: &T, errors: &mut Errors) {
        self(model, errors);
    }
}
