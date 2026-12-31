use crate::validations::ValidationRule;

/// A reusable collection of model-specific validation rules.
#[derive(Clone, Default)]
pub struct ValidationSet<T> {
    rules: Vec<ValidationRule<T>>,
}

mod add;
mod add_each;
mod attributes;
mod clear;
mod is_empty;
mod len;
mod new;
mod remove_attribute;
mod rules_for;
mod validate;
mod validate_strict;
