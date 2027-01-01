//! Reusable generic factories for constructing model instances from defaults.

mod assign_attributes;
mod assign_parameters;
mod build;
mod build_validated;
mod build_validated_with;
mod build_validated_with_context;
mod build_with;
mod builder;
mod default;
mod new;
mod set_attribute;

use serde_json::{Map, Value};
use std::marker::PhantomData;

/// Stores reusable default attributes for building multiple model instances.
pub struct ModelFactory<M> {
    pub(super) attributes: Map<String, Value>,
    pub(super) model: PhantomData<fn() -> M>,
}
