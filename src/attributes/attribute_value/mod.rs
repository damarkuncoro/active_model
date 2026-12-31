use crate::attributes::DecimalValue;
use chrono::{DateTime, NaiveDate, NaiveTime, Utc};
use serde_json::Value;

/// Typed Rust value stored for a registered attribute.
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeValue {
    Null,
    Json(Value),
    String(String),
    Integer(i64),
    Float(f64),
    Boolean(bool),
    Date(NaiveDate),
    Time(NaiveTime),
    DateTime(DateTime<Utc>),
    Decimal(DecimalValue),
    Binary(Vec<u8>),
}

mod from_cast_value;
mod parse_time;
mod to_json_value;
