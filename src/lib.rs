//! Rails Active Model-inspired traits and helpers for Rust model structs.
//!
//! Each feature is available from its own module, with the main traits also
//! re-exported at the crate root and through [`prelude`].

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
/// Traits that combine Active Model behavior.
pub mod model;
/// Model naming conventions.
pub mod naming;
/// Commonly used model traits.
pub mod prelude;
/// Serde-backed serialization helpers.
pub mod serialization;
/// Validation helpers and the `Validate` trait.
pub mod validations;

pub use attributes::{
    AttributeAccess, AttributeDefinition, AttributeError, AttributeKind, AttributeOrigin,
    AttributeSet, AttributeType, AttributeTypeRegistry, AttributeValue, DecimalValue,
};
pub use callbacks::Callbacks;
pub use conversion::Conversion;
pub use dirty::{AttributeTracker, Dirty};
pub use error::Error;
pub use errors::Errors;
pub use model::ActiveModel;
pub use naming::{ActiveModelName, ModelName};
pub use serialization::{ActiveModelSerializer, SerializationOptions};
pub use validations::{
    cast_numeric_string, validate_absence, validate_acceptance, validate_acceptance_values,
    validate_checkbox_acceptance, validate_comparison, validate_comparison_with_model,
    validate_confirmation, validate_exclusion, validate_exclusion_any,
    validate_exclusion_any_with_model, validate_exclusion_range,
    validate_exclusion_range_with_model, validate_exclusion_with_model, validate_format,
    validate_format_with_model, validate_format_with_options, validate_format_without,
    validate_inclusion, validate_inclusion_each, validate_inclusion_each_with_model,
    validate_inclusion_range, validate_inclusion_range_with_model, validate_inclusion_with_model,
    validate_length, validate_length_with_model, validate_length_with_options,
    validate_model_acceptance, validate_model_acceptance_with_values, validate_model_confirmation,
    validate_numeric_string, validate_numericality, validate_numericality_with_model,
    validate_numericality_with_options, validate_presence, validate_string_confirmation,
    validation_each, AcceptanceValue, ComparisonOptions, ConfirmationAccess, ConfirmationAttribute,
    DynamicComparisonOptions, DynamicLengthOptions, DynamicNumericalityOptions, FormatOptions,
    HasLength, IsPresent, LengthOptions, NumericalValue, NumericalityOptions,
    StrictValidationError, ToAcceptanceValue, Validate, ValidateWithCallbacks, ValidationOptions,
    ValidationRule, ValidationSet, ValidationValueState, VirtualAcceptanceAccess,
    VirtualAcceptanceAttribute,
};
