/// Acceptance checks for agreement fields and checkboxes.
pub mod acceptance;
/// Ordered and equality comparisons between values.
pub mod comparison;
/// Confirmation checks for paired values.
pub mod confirmation;
/// Regular-expression format checks.
pub mod format;
/// Locale-aware validation message catalogs.
pub mod i18n;
/// Inclusion and exclusion checks.
pub mod inclusion;
/// Length checks for strings and collections.
pub mod length;
/// Reusable model-level validator objects.
pub mod model_validator;
/// Numeric boundary checks.
pub mod numericality;
/// Additional integer and parity numericality rules.
pub mod numericality_options;
/// Presence and absence checks.
pub mod presence;
mod validate_or_error;
mod validate_or_error_with_context;
/// Callback-aware validation runner.
pub mod validate_with_callbacks;
/// Errors returned when validation does not pass.
mod validation_error;
/// Shared rule options and strict validation errors.
pub mod validation_options;
/// Reusable conditional validation rules.
pub mod validation_rule;
/// Collections of validation rules.
pub mod validation_set;
mod validation_state;

pub use acceptance::{
    validate_acceptance, validate_acceptance_values, validate_checkbox_acceptance,
    validate_model_acceptance, validate_model_acceptance_with_values, AcceptanceValue,
    ToAcceptanceValue, VirtualAcceptanceAccess, VirtualAcceptanceAttribute,
};
pub use comparison::{
    validate_comparison, validate_comparison_with_model, ComparisonOptions,
    DynamicComparisonOptions,
};
pub use confirmation::{
    validate_confirmation, validate_model_confirmation, validate_string_confirmation,
    ConfirmationAccess, ConfirmationAttribute,
};
pub use format::{
    validate_format, validate_format_with_model, validate_format_with_options,
    validate_format_without, FormatOptions,
};
pub use i18n::ValidationCatalog;
pub use inclusion::{
    validate_exclusion, validate_exclusion_any, validate_exclusion_any_with_model,
    validate_exclusion_range, validate_exclusion_range_with_model, validate_exclusion_with_model,
    validate_inclusion, validate_inclusion_each, validate_inclusion_each_with_model,
    validate_inclusion_range, validate_inclusion_range_with_model, validate_inclusion_with_model,
};
pub use length::{
    validate_length, validate_length_with_model, validate_length_with_options,
    DynamicLengthOptions, HasLength, LengthOptions, LengthTarget,
};
pub use model_validator::ModelValidator;
pub use numericality::validate_numericality;
pub use numericality_options::{
    cast_numeric_string, validate_attribute_numericality, validate_numeric_string,
    validate_numericality_with_model, validate_numericality_with_options,
    DynamicNumericalityOptions, NumericTarget, NumericalValue, NumericalityOptions,
};
pub use presence::{validate_absence, validate_presence, IsPresent};
pub use validate_or_error::validate_or_error;
pub use validate_or_error_with_context::validate_or_error_with_context;
pub use validate_with_callbacks::ValidateWithCallbacks;
pub use validation_error::ValidationError;
pub use validation_options::{StrictValidationError, ValidationOptions, ValidationValueState};
pub use validation_rule::{validation_each, ValidationRule};
pub use validation_set::ValidationSet;
pub use validation_state::ValidationState;

/// Declares a type's rules once and wires them to `Validate` for all contexts.
/// Rules can use `ValidationRule::on`, `when`, `unless`, and shared options.
#[macro_export]
macro_rules! declare_model_validations {
    ($model:ty, {
        presence: [$($present:literal),+ $(,)?],
        absence: [$($absent:literal),+ $(,)?] $(,)?
    }) => {
        impl $crate::Validate for $model {
            fn validate(&self, errors: &mut $crate::Errors) {
                for attribute in [$($present),+] {
                    let value = $crate::AttributeAccess::read_attribute(self, attribute)
                        .unwrap_or(&$crate::serde_json::Value::Null);
                    $crate::validate_presence(attribute, value, errors, None);
                }
                for attribute in [$($absent),+] {
                    let value = $crate::AttributeAccess::read_attribute(self, attribute)
                        .unwrap_or(&$crate::serde_json::Value::Null);
                    $crate::validate_absence(attribute, value, errors, None);
                }
            }
        }
    };
    ($model:ty, { absence: [$($attribute:literal),+ $(,)?] }) => {
        impl $crate::Validate for $model {
            fn validate(&self, errors: &mut $crate::Errors) {
                for attribute in [$($attribute),+] {
                    let value = $crate::AttributeAccess::read_attribute(self, attribute)
                        .unwrap_or(&$crate::serde_json::Value::Null);
                    $crate::validate_absence(attribute, value, errors, None);
                }
            }
        }
    };
    ($model:ty, { presence: [$($attribute:literal),+ $(,)?] }) => {
        impl $crate::Validate for $model {
            fn validate(&self, errors: &mut $crate::Errors) {
                for attribute in [$($attribute),+] {
                    let value = $crate::AttributeAccess::read_attribute(self, attribute)
                        .unwrap_or(&$crate::serde_json::Value::Null);
                    $crate::validate_presence(attribute, value, errors, None);
                }
            }
        }
    };
    ($model:ty, { $($rule:expr),* $(,)? }) => {
        impl $model {
            pub fn validation_rules() -> $crate::ValidationSet<Self> {
                let mut rules = $crate::ValidationSet::new();
                $(rules.add($rule);)*
                rules
            }
        }
        impl $crate::Validate for $model {
            fn validate(&self, errors: &mut $crate::Errors) {
                Self::validation_rules().validate(self, None, errors);
            }
            fn validate_with_context(&self, context: Option<&str>, errors: &mut $crate::Errors) {
                Self::validation_rules().validate(self, context, errors);
            }
        }
    };
}

use crate::errors::Errors;

pub trait Validate {
    fn validate(&self, errors: &mut Errors);

    fn validate_with_context(&self, _context: Option<&str>, errors: &mut Errors) {
        self.validate(errors);
    }

    fn is_valid(&self) -> bool {
        let mut errors = Errors::new();
        self.validate(&mut errors);
        errors.is_empty()
    }

    fn errors(&self) -> Errors {
        let mut errors = Errors::new();
        self.validate(&mut errors);
        errors
    }

    fn errors_with_context(&self, context: Option<&str>) -> Errors {
        let mut errors = Errors::new();
        self.validate_with_context(context, &mut errors);
        errors
    }

    fn is_valid_with_context(&self, context: Option<&str>) -> bool {
        self.errors_with_context(context).is_empty()
    }
}
