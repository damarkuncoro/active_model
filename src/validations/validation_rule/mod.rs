use crate::errors::Errors;
use crate::validations::ValidationCatalog;
use crate::validations::{ValidationOptions, ValidationValueState};
use std::sync::Arc;

type Condition<T> = Arc<dyn Fn(&T) -> bool + Send + Sync>;
type Validator<T> = Arc<dyn Fn(&T, &mut Errors) + Send + Sync>;
type ValueState<T> = Arc<dyn Fn(&T) -> ValidationValueState + Send + Sync>;
type ValueDisplay<T> = Arc<dyn Fn(&T) -> String + Send + Sync>;

/// One reusable model validation with optional context, conditions, and options.
pub struct ValidationRule<T> {
    attribute: String,
    contexts: Vec<String>,
    except_contexts: Vec<String>,
    conditions: Vec<Condition<T>>,
    unless_conditions: Vec<Condition<T>>,
    value_state: Option<ValueState<T>>,
    value_display: Option<ValueDisplay<T>>,
    options: ValidationOptions,
    catalog: Option<(String, Arc<ValidationCatalog>)>,
    model_key: Option<String>,
    validator: Validator<T>,
}

mod allow_blank;
mod allow_nil;
mod attribute;
mod clone_impl;
mod count;
mod except_on;
mod humanize_attribute;
mod interpolate;
mod message;
mod new;
mod on;
mod on_any;
mod options;
mod run;
mod strict;
mod unless;
mod validation_each;
mod when;
mod with_catalog;
mod with_model_key;
mod with_registered_attribute;
mod with_validator;
mod with_value_state;

pub use validation_each::validation_each;
