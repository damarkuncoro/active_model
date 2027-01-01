//! Rails Active Model-inspired traits and helpers for Rust model structs.
//!
//! Each feature is available from its own module, with the main traits also
//! re-exported at the crate root and through [`prelude`].

/// Typed in-memory association keys and lookup indexes.
pub mod associations;
/// Attribute storage helpers.
pub mod attributes;
/// Model lifecycle callback contracts.
pub mod callbacks;
/// Model key and parameter conversion.
pub mod conversion;
/// Attribute and model change tracking.
pub mod dirty;
/// A single validation error.
pub mod error;
/// Validation error collections.
pub mod errors;
/// Runtime checks for Active Model interface contracts.
pub mod lint;
/// Traits that combine Active Model behavior.
pub mod model;
/// Model naming conventions.
pub mod naming;
/// Commonly used model traits.
pub mod prelude;
/// BCrypt-backed password storage and authentication helpers.
pub mod secure_password;
/// Serde-backed serialization helpers.
pub mod serialization;
/// Model-level translation lookup helpers.
pub mod translation;
/// Validation helpers and the `Validate` trait.
pub mod validations;
/// Version metadata for the crate.
pub mod version;

pub use associations::{AssociationIndex, BelongsTo, HasMany, HasOne};
pub use attributes::{
    assign_attributes_with_handler, assign_parameters, AttributeAccess, AttributeAssignmentError,
    AttributeDefinition, AttributeError, AttributeKind, AttributeMethods, AttributeOrigin,
    AttributeParameters, AttributeSet, AttributeType, AttributeTypeRegistry, AttributeValue,
    DecimalValue, MissingAttributeError, RangeError, SliceAttributes, ValuesAt,
};
pub use callbacks::{
    validate_with_callbacks, CallbackAborted, CallbackChain, Callbacks, VALIDATION_EVENT,
};
pub use conversion::Conversion;
pub use dirty::{AttributeDirty, AttributeTracker, Dirty};
pub use error::{Error, ErrorDetail};
pub use errors::{Errors, NestedError};
pub use lint::{Lint, LintFailure};
pub use model::{ActiveModel, ActiveModelApi, ActiveModelBuilder, ModelBuildError, ModelFactory};
pub use naming::{ActiveModelName, Inflections, ModelName};
pub use secure_password::{SecurePassword, SecurePasswordAccess};
pub use serde_json;
pub use serialization::{
    ActiveModelSerializer, ActiveModelXmlSerializer, ExtendedSerializationOptions,
    NestedSerializationOptions, NestedXmlSerializationOptions, SerializationOptions,
    XmlSerializationOptions,
};
pub use translation::Translation;

/// Delegates the [`Dirty`] contract to an `AttributeSet` field.
///
/// The model still owns its `AttributeSet`; this macro only supplies the
/// standard dirty-state methods that forward to the named field.
#[macro_export]
macro_rules! delegate_attribute_set_dirty {
    ($model:ty, $field:ident) => {
        impl $crate::Dirty for $model {
            fn is_changed(&self) -> bool {
                $crate::Dirty::is_changed(&self.$field)
            }

            fn changed_attributes(&self) -> Vec<String> {
                $crate::Dirty::changed_attributes(&self.$field)
            }

            fn was_changed(&self, attribute: &str) -> bool {
                $crate::Dirty::was_changed(&self.$field, attribute)
            }

            fn changes_applied(&mut self) {
                $crate::Dirty::changes_applied(&mut self.$field);
            }

            fn clear_changes_information(&mut self) {
                $crate::Dirty::clear_changes_information(&mut self.$field);
            }

            fn restore_attributes(&mut self) {
                $crate::Dirty::restore_attributes(&mut self.$field);
            }
        }
    };
}

/// Generates typed getters and setters backed by a model's `AttributeSet`.
///
/// The model must implement [`AttributeAccess`], and each named attribute must
/// be registered in its schema before a generated setter is called.
#[macro_export]
macro_rules! declare_attribute_accessors {
    ($model:ty, { $($attribute:ident : $value_type:ty => $getter:ident, $setter:ident;)* }) => {
        impl $model {
            $(
                pub fn $getter(&self) -> Option<$value_type> {
                    $crate::AttributeAccess::read_attribute(self, stringify!($attribute))
                        .cloned()
                        .and_then(|value| $crate::serde_json::from_value(value).ok())
                }

                pub fn $setter(
                    &mut self,
                    value: $value_type,
                ) -> Result<(), $crate::AttributeError>
                where
                    $crate::serde_json::Value: From<$value_type>,
                {
                    $crate::AttributeAccess::write_attribute(
                        self,
                        stringify!($attribute),
                        $crate::serde_json::Value::from(value),
                    )
                }
            )*
        }
    };
}

/// Generates static alias getters/setters that delegate to declared accessors.
#[macro_export]
macro_rules! declare_attribute_aliases {
    ($model:ty, { $($alias:ident : $value_type:ty => $alias_getter:ident, $alias_setter:ident = $getter:ident, $setter:ident;)* }) => {
        impl $model {
            $(
                pub fn $alias_getter(&self) -> Option<$value_type> {
                    self.$getter()
                }

                pub fn $alias_setter(
                    &mut self,
                    value: $value_type,
                ) -> Result<(), $crate::AttributeError> {
                    self.$setter(value)
                }
            )*
        }
    };
}

/// Generates compile-time attribute methods for named model fields.
///
/// Each method name is explicit because Rust does not support identifier
/// concatenation in declarative macros. The generated methods are resolved
/// statically and delegate to [`AttributeMethods`].
#[macro_export]
macro_rules! declare_attribute_methods {
    (
        $model:ty, {
            clear { $($clear_method:ident => $clear_attribute:literal;)* }
            present { $($present_method:ident => $present_attribute:literal;)* }
            has { $($has_method:ident => $has_attribute:literal;)* }
        }
    ) => {
        impl $model {
            $(
                pub fn $clear_method(&mut self) -> Result<(), $crate::AttributeError> {
                    $crate::AttributeMethods::clear_attribute(self, $clear_attribute)
                }
            )*
            $(
                pub fn $present_method(&self) -> bool {
                    $crate::AttributeMethods::attribute_present(self, $present_attribute)
                }
            )*
            $(
                pub fn $has_method(&self) -> bool {
                    $crate::AttributeMethods::has_attribute(self, $has_attribute)
                }
            )*
        }
    };
}

/// Connects a model field to the generic `SecurePasswordAccess` API.
#[macro_export]
macro_rules! declare_secure_password {
    ($model:ty, $field:ident) => {
        impl $crate::SecurePasswordAccess for $model {
            fn secure_password_state(&self) -> &$crate::SecurePassword {
                &self.$field
            }

            fn secure_password_state_mut(&mut self) -> &mut $crate::SecurePassword {
                &mut self.$field
            }
        }
    };
}

/// Declares an `AttributeSet` schema plus model accessors in one place.
///
/// The model type must be a struct with an `attributes: AttributeSet` field.
#[macro_export]
macro_rules! declare_model_attributes {
    ($model:ty, builder $builder:ident, { $($attribute:ident : $value_type:ty => $getter:ident, $setter:ident, $kind:expr, $default:expr;)* }) => {
        $crate::declare_model_attributes!($model, {
            $($attribute: $value_type => $getter, $setter, $kind, $default;)*
        });

        pub struct $builder {
            $($attribute: Option<$value_type>,)*
        }

        impl ::std::default::Default for $builder {
            fn default() -> Self {
                Self { $($attribute: None,)* }
            }
        }

        impl $builder {
            $(
                pub fn $attribute(mut self, value: impl Into<$value_type>) -> Self {
                    self.$attribute = Some(value.into());
                    self
                }
            )*

            pub fn build(self) -> Result<$model, $crate::AttributeError> {
                let mut model = <$model>::default();
                $(
                    if let Some(value) = self.$attribute {
                        model.$setter(value)?;
                    }
                )*
                Ok(model)
            }

            pub fn build_validated(self) -> Result<$model, $crate::ModelBuildError>
            where
                $model: $crate::Validate,
            {
                let model = self.build().map_err($crate::ModelBuildError::Attribute)?;
                let errors = $crate::Validate::errors(&model);
                if errors.is_empty() {
                    Ok(model)
                } else {
                    Err($crate::ModelBuildError::Validation(errors))
                }
            }
        }

        impl $model {
            pub fn builder() -> $builder {
                <$builder>::default()
            }
        }
    };
    ($model:ty, { $($attribute:ident : $value_type:ty => $getter:ident, $setter:ident, $kind:expr, $default:expr;)* }) => {
        impl ::std::default::Default for $model {
            fn default() -> Self {
                let mut attributes = $crate::AttributeSet::new();
                $(
                    attributes
                        .register(stringify!($attribute), $kind, $default)
                        .expect("declared model attribute schema must be valid");
                )*
                Self { attributes }
            }
        }

        impl $crate::AttributeAccess for $model {
            fn attribute_set(&self) -> &$crate::AttributeSet {
                &self.attributes
            }

            fn attribute_set_mut(&mut self) -> &mut $crate::AttributeSet {
                &mut self.attributes
            }
        }

        $crate::declare_attribute_accessors!($model, {
            $($attribute: $value_type => $getter, $setter;)*
        });
    };
}

/// Declares an attribute-backed model, its typed builder, and validation rules.
///
/// This macro reduces the standard form-object setup to one declaration. The
/// generated model owns an `AttributeSet` field named `attributes`.
#[macro_export]
macro_rules! declare_active_model {
    (
        $(#[$meta:meta])*
        $visibility:vis struct $model:ident {
            builder: $builder:ident,
            attributes: {
                $($attribute:ident : $value_type:ty => $getter:ident, $setter:ident, $kind:expr, $default:expr;)*
            },
            validations: {
                $($validation:tt)*
            }
        }
    ) => {
        $(#[$meta])*
        $visibility struct $model {
            attributes: $crate::AttributeSet,
        }

        $crate::declare_model_attributes!($model, builder $builder, {
            $($attribute: $value_type => $getter, $setter, $kind, $default;)*
        });

        $crate::declare_model_validations!($model, {
            $($validation)*
        });
    };
}
pub use validations::{
    cast_numeric_string, validate_absence, validate_acceptance, validate_acceptance_values,
    validate_attribute_numericality, validate_checkbox_acceptance, validate_comparison,
    validate_comparison_with_model, validate_confirmation, validate_exclusion,
    validate_exclusion_any, validate_exclusion_any_with_model, validate_exclusion_range,
    validate_exclusion_range_with_model, validate_exclusion_with_model, validate_format,
    validate_format_with_model, validate_format_with_options, validate_format_without,
    validate_inclusion, validate_inclusion_each, validate_inclusion_each_with_model,
    validate_inclusion_range, validate_inclusion_range_with_model, validate_inclusion_with_model,
    validate_length, validate_length_with_model, validate_length_with_options,
    validate_model_acceptance, validate_model_acceptance_with_values, validate_model_confirmation,
    validate_numeric_string, validate_numericality, validate_numericality_with_model,
    validate_numericality_with_options, validate_or_error, validate_or_error_with_context,
    validate_presence, validate_string_confirmation, validation_each, AcceptanceValue,
    ComparisonOptions, ConfirmationAccess, ConfirmationAttribute, DynamicComparisonOptions,
    DynamicLengthOptions, DynamicNumericalityOptions, FormatOptions, HasLength, IsPresent,
    LengthOptions, ModelValidator, NumericalValue, NumericalityOptions, StrictValidationError,
    ToAcceptanceValue, Validate, ValidateWithCallbacks, ValidationCatalog, ValidationError,
    ValidationOptions, ValidationRule, ValidationSet, ValidationState, ValidationValueState,
    VirtualAcceptanceAccess, VirtualAcceptanceAttribute,
};
