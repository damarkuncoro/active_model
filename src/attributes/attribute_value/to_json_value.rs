use super::AttributeValue;
use chrono::SecondsFormat;
use serde_json::Value;

impl AttributeValue {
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
