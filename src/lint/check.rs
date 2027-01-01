use super::LintFailure;
use crate::{ActiveModel, Conversion};

/// Runs the core model naming, conversion, and validation contract checks.
pub struct Lint;

impl Lint {
    pub fn check<M: ActiveModel>(model: &M) -> Result<(), Vec<LintFailure>> {
        let mut failures = Vec::new();
        let name = M::model_name();
        for (field, value) in [
            ("name", name.name.as_str()),
            ("singular", name.singular.as_str()),
            ("plural", name.plural.as_str()),
            ("element", name.element.as_str()),
            ("param_key", name.param_key.as_str()),
            ("route_key", name.route_key.as_str()),
            ("i18n_key", name.i18n_key.as_str()),
        ] {
            if value.trim().is_empty() {
                failures.push(LintFailure::new(
                    "model_name",
                    format!("model name field `{field}` must not be empty"),
                ));
            }
        }

        if !std::ptr::eq(model, Conversion::to_model(model)) {
            failures.push(LintFailure::new(
                "to_model",
                "to_model must return the same model instance",
            ));
        }
        if model.is_valid() != model.errors().is_empty() {
            failures.push(LintFailure::new(
                "validation_state",
                "is_valid and errors must report a consistent validation state",
            ));
        }
        if model.is_new_record() == model.persisted() {
            failures.push(LintFailure::new(
                "persistence_state",
                "is_new_record and persisted must report opposite states",
            ));
        }

        if failures.is_empty() {
            Ok(())
        } else {
            Err(failures)
        }
    }
}
