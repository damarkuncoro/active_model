use crate::errors::Errors;

mod closure_impl;

/// Reusable validator object passed a model and its mutable error collection.
pub trait ModelValidator<T>: Send + Sync {
    fn validate(&self, model: &T, errors: &mut Errors);
}
