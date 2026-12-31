use super::{AttributeNormalization, Normalizer};
use serde_json::Value;
use std::sync::Arc;

impl AttributeNormalization {
    pub(crate) fn new<F>(apply_to_nil: bool, normalize: F) -> Self
    where
        F: Fn(&Value) -> Value + Send + Sync + 'static,
    {
        Self {
            apply_to_nil,
            normalize: Arc::new(normalize) as Normalizer,
        }
    }
}
