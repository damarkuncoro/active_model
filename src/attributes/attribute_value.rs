use crate::attributes::{AttributeKind, DecimalValue};
use chrono::{DateTime, NaiveDate, NaiveTime, SecondsFormat, Utc};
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

impl AttributeValue {
    pub(crate) fn from_cast_value(kind: AttributeKind, value: &Value) -> Option<Self> {
        if value.is_null() {
            return Some(Self::Null);
        }
        match kind {
            AttributeKind::Json => Some(Self::Json(value.clone())),
            AttributeKind::String => value.as_str().map(|value| Self::String(value.to_owned())),
            AttributeKind::Integer => value.as_i64().map(Self::Integer),
            AttributeKind::Float => value.as_f64().map(Self::Float),
            AttributeKind::Boolean => value.as_bool().map(Self::Boolean),
            AttributeKind::Date => value
                .as_str()
                .and_then(|value| NaiveDate::parse_from_str(value, "%Y-%m-%d").ok())
                .map(Self::Date),
            AttributeKind::Time => value.as_str().and_then(parse_time).map(Self::Time),
            AttributeKind::DateTime => value
                .as_str()
                .and_then(|value| DateTime::parse_from_rfc3339(value).ok())
                .map(|value| Self::DateTime(value.with_timezone(&Utc))),
            AttributeKind::Decimal => value
                .as_str()
                .and_then(|value| value.parse().ok())
                .map(Self::Decimal),
            AttributeKind::Binary => value
                .as_array()
                .and_then(|values| {
                    values
                        .iter()
                        .map(|value| value.as_u64())
                        .collect::<Option<Vec<_>>>()
                })
                .and_then(|values| {
                    values
                        .into_iter()
                        .map(|value| u8::try_from(value).ok())
                        .collect::<Option<Vec<_>>>()
                })
                .map(Self::Binary),
        }
    }

    pub(crate) fn to_json_value(&self) -> Value {
        match self {
            Self::Null => Value::Null,
            Self::Json(value) => value.clone(),
            Self::String(value) => Value::String(value.clone()),
            Self::Integer(value) => Value::from(*value),
            Self::Float(value) => serde_json::Number::from_f64(*value)
                .map(Value::Number)
                .unwrap_or(Value::Null),
            Self::Boolean(value) => Value::Bool(*value),
            Self::Date(value) => Value::String(value.to_string()),
            Self::Time(value) => Value::String(value.format("%H:%M:%S%.f").to_string()),
            Self::DateTime(value) => {
                Value::String(value.to_rfc3339_opts(SecondsFormat::AutoSi, true))
            }
            Self::Decimal(value) => Value::String(value.to_string()),
            Self::Binary(value) => Value::Array(value.iter().copied().map(Value::from).collect()),
        }
    }
}

fn parse_time(value: &str) -> Option<NaiveTime> {
    ["%H:%M:%S%.f", "%H:%M:%S", "%H:%M"]
        .iter()
        .find_map(|format| NaiveTime::parse_from_str(value, format).ok())
}
