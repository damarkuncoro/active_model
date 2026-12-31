use serde_json::Value;
use std::collections::HashMap;
use std::sync::Arc;

type CastFunction = Arc<dyn Fn(Value) -> Result<Value, String> + Send + Sync>;

/// Registry of application-defined attribute casting functions.
#[derive(Clone, Default)]
pub struct AttributeTypeRegistry {
    types: HashMap<String, CastFunction>,
}

mod cast;
mod contains;
mod debug;
mod inherit;
mod register;
