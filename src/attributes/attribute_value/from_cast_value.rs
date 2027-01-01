use super::parse_time::parse_time;
use super::AttributeValue;
use crate::attributes::AttributeKind;
use chrono::{DateTime, NaiveDate, Utc};
use serde_json::Value;

impl AttributeValue {
    pub(crate) fn from_cast_value(kind: AttributeKind, value: &Value) -> Option<Self> {
        if value.is_null() {
            return Some(Self::Null);
        }
        match kind {
            AttributeKind::Json => Some(Self::Json(value.clone())),
            AttributeKind::String => value.as_str().map(|value| Self::String(value.to_owned())),
            AttributeKind::Integer | AttributeKind::IntegerWithLimit(_) => {
                value.as_i64().map(Self::Integer)
            }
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
}
