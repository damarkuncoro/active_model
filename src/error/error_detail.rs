use serde_json::Value;
use std::collections::HashMap;

/// Structured type and metadata for one validation error.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ErrorDetail {
    pub error: String,
    pub options: HashMap<String, Value>,
}
