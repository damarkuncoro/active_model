use serde_json::Value;
use std::sync::Arc;

type Normalizer = Arc<dyn Fn(&Value) -> Value + Send + Sync>;

#[derive(Clone)]
pub(crate) struct AttributeNormalization {
    apply_to_nil: bool,
    normalize: Normalizer,
}

mod apply;
mod debug;
mod new;
