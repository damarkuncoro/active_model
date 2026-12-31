use serde_json::Value;
use std::fmt;
use std::sync::Arc;

type Normalizer = Arc<dyn Fn(&Value) -> Value + Send + Sync>;

#[derive(Clone)]
pub(crate) struct AttributeNormalization {
    apply_to_nil: bool,
    normalize: Normalizer,
}

impl AttributeNormalization {
    pub(crate) fn new<F>(apply_to_nil: bool, normalize: F) -> Self
    where
        F: Fn(&Value) -> Value + Send + Sync + 'static,
    {
        Self {
            apply_to_nil,
            normalize: Arc::new(normalize),
        }
    }

    pub(crate) fn apply(&self, value: &Value) -> Option<Value> {
        if value.is_null() && !self.apply_to_nil {
            None
        } else {
            Some((self.normalize)(value))
        }
    }
}

impl fmt::Debug for AttributeNormalization {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AttributeNormalization")
            .field("apply_to_nil", &self.apply_to_nil)
            .finish_non_exhaustive()
    }
}
