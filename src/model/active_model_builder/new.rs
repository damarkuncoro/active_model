use super::ActiveModelBuilder;
use serde_json::{Map, Value};
use std::marker::PhantomData;

impl<M> ActiveModelBuilder<M> {
    /// Starts building a model from an empty set of attributes.
    pub fn new() -> Self {
        Self {
            attributes: Map::<String, Value>::new(),
            model: PhantomData,
        }
    }
}
