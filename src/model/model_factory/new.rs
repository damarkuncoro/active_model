use super::ModelFactory;
use serde_json::{Map, Value};
use std::marker::PhantomData;

impl<M> ModelFactory<M> {
    /// Creates a reusable factory with no explicit attribute overrides.
    pub fn new() -> Self {
        Self {
            attributes: Map::<String, Value>::new(),
            model: PhantomData,
        }
    }
}
