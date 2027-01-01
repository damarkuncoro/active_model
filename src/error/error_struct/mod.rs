use serde_json::Value;
use std::collections::HashMap;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub attribute: String,
    pub kind: String,
    pub message: String,
    pub options: HashMap<String, Value>,
}

mod detail;
mod display;
mod full_message;
mod humanize;
mod matches;
mod new;
mod strict_matches;
