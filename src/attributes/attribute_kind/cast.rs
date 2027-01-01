use super::invalid::invalid;
use super::parse_time::parse_time;
use super::AttributeKind;
use crate::attributes::{AttributeError, DecimalValue};
use chrono::{DateTime, NaiveDate, SecondsFormat, Utc};
use serde_json::Value;
use std::str::FromStr;

impl AttributeKind {
    pub(crate) fn cast(self, attribute: &str, value: Value) -> Result<Value, AttributeError> {
        if value.is_null() || self == Self::Json {
            return Ok(value);
        }

        let cast = match self {
            Self::Json => return Ok(value),
            Self::String => match value {
                Value::String(_) => return Ok(value),
                Value::Bool(value) => Value::String(value.to_string()),
                Value::Number(value) => Value::String(value.to_string()),
                other => return Err(invalid(attribute, self, other)),
            },
            Self::Integer => cast_integer(attribute, value, 8)?,
            Self::IntegerWithLimit(limit_bytes) => cast_integer(attribute, value, limit_bytes)?,
            Self::Float => match value {
                Value::Number(number) => number
                    .as_f64()
                    .and_then(serde_json::Number::from_f64)
                    .map(Value::Number)
                    .ok_or_else(|| invalid(attribute, self, Value::Number(number)))?,
                Value::String(string) if string.trim().is_empty() => Value::Null,
                Value::String(string) => string
                    .trim()
                    .parse::<f64>()
                    .ok()
                    .and_then(serde_json::Number::from_f64)
                    .map(Value::Number)
                    .ok_or_else(|| invalid(attribute, self, Value::String(string)))?,
                other => return Err(invalid(attribute, self, other)),
            },
            Self::Boolean => match value {
                Value::Bool(_) => return Ok(value),
                Value::Number(number) => Value::Bool(number.as_f64().unwrap_or_default() != 0.0),
                Value::String(string) => {
                    let normalized = string.trim().to_ascii_lowercase();
                    if normalized.is_empty() {
                        Value::Null
                    } else if matches!(normalized.as_str(), "0" | "f" | "false" | "off") {
                        Value::Bool(false)
                    } else {
                        Value::Bool(true)
                    }
                }
                other => return Err(invalid(attribute, self, other)),
            },
            Self::Date => match value {
                Value::String(string) => NaiveDate::parse_from_str(&string, "%Y-%m-%d")
                    .map(|date| Value::String(date.to_string()))
                    .map_err(|_| invalid(attribute, self, Value::String(string)))?,
                other => return Err(invalid(attribute, self, other)),
            },
            Self::Time => match value {
                Value::String(string) => parse_time(&string)
                    .map(|time| Value::String(time.format("%H:%M:%S%.f").to_string()))
                    .ok_or_else(|| invalid(attribute, self, Value::String(string)))?,
                other => return Err(invalid(attribute, self, other)),
            },
            Self::DateTime => match value {
                Value::String(string) => DateTime::parse_from_rfc3339(&string)
                    .map(|datetime| {
                        Value::String(
                            datetime
                                .with_timezone(&Utc)
                                .to_rfc3339_opts(SecondsFormat::AutoSi, true),
                        )
                    })
                    .map_err(|_| invalid(attribute, self, Value::String(string)))?,
                other => return Err(invalid(attribute, self, other)),
            },
            Self::Decimal => {
                let text = match value {
                    Value::String(string) => string,
                    Value::Number(number) => number.to_string(),
                    other => return Err(invalid(attribute, self, other)),
                };
                DecimalValue::from_str(&text)
                    .map(|decimal| Value::String(decimal.to_string()))
                    .map_err(|_| invalid(attribute, self, Value::String(text)))?
            }
            Self::Binary => match value {
                Value::Array(bytes) => {
                    let valid_bytes = bytes
                        .iter()
                        .all(|byte| byte.as_u64().is_some_and(|byte| u8::try_from(byte).is_ok()));
                    if valid_bytes {
                        Value::Array(bytes)
                    } else {
                        return Err(invalid(attribute, self, Value::Array(bytes)));
                    }
                }
                other => return Err(invalid(attribute, self, other)),
            },
        };

        Ok(cast)
    }
}

fn cast_integer(attribute: &str, value: Value, limit_bytes: u8) -> Result<Value, AttributeError> {
    if !(1..=8).contains(&limit_bytes) {
        return Err(AttributeError::InvalidIntegerLimit {
            attribute: attribute.to_owned(),
            limit_bytes,
        });
    }

    let bits = u32::from(limit_bytes) * 8;
    let minimum = (-(1_i128 << (bits - 1))) as i64;
    let maximum = ((1_i128 << (bits - 1)) - 1) as i64;
    let parsed = match value {
        Value::Number(number) => match number.as_i64() {
            Some(value) => value,
            None if number.as_u64().is_some() => {
                return Err(AttributeError::OutOfRange(
                    crate::attributes::RangeError::new(
                        attribute,
                        number.to_string(),
                        minimum,
                        maximum,
                    ),
                ));
            }
            None => {
                return Err(invalid(
                    attribute,
                    AttributeKind::integer_with_limit(limit_bytes),
                    Value::Number(number),
                ));
            }
        },
        Value::String(string) if string.trim().is_empty() => return Ok(Value::Null),
        Value::String(string) => match string.trim().parse::<i64>() {
            Ok(value) => value,
            Err(error)
                if matches!(
                    error.kind(),
                    std::num::IntErrorKind::PosOverflow | std::num::IntErrorKind::NegOverflow
                ) =>
            {
                return Err(AttributeError::OutOfRange(
                    crate::attributes::RangeError::new(attribute, string, minimum, maximum),
                ));
            }
            Err(_) => {
                return Err(invalid(
                    attribute,
                    AttributeKind::integer_with_limit(limit_bytes),
                    Value::String(string),
                ));
            }
        },
        other => {
            return Err(invalid(
                attribute,
                AttributeKind::integer_with_limit(limit_bytes),
                other,
            ));
        }
    };

    if !(minimum..=maximum).contains(&parsed) {
        return Err(AttributeError::OutOfRange(
            crate::attributes::RangeError::new(attribute, parsed.to_string(), minimum, maximum),
        ));
    }
    Ok(Value::Number(parsed.into()))
}
