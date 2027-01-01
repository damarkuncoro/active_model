//! Generic, fluent construction for any [`ActiveModelApi`] model.

mod assign_attributes;
mod assign_parameters;
mod build;
mod build_validated;
mod build_validated_with_context;
mod default;
mod new;
mod set_attribute;

use serde_json::Map;
use serde_json::Value;
use std::marker::PhantomData;

/// Collects named JSON attributes and builds any default-constructible model.
///
/// Attribute names are checked against the model schema when [`build`](Self::build)
/// is called. Registered attribute types are cast by the model's `AttributeSet`.
pub struct ActiveModelBuilder<M> {
    pub(super) attributes: Map<String, Value>,
    pub(super) model: PhantomData<fn() -> M>,
}
