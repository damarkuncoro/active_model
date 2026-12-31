use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;

/// Field selection options for JSON serialization.
#[derive(Debug, Clone, Copy, Default)]
pub struct SerializationOptions<'a> {
    pub only: Option<&'a [&'a str]>,
    pub except: &'a [&'a str],
}

pub trait ActiveModelSerializer: Serialize {
    fn as_json(&self) -> Result<Value, serde_json::Error> {
        serde_json::to_value(self)
    }

    fn to_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }

    /// Serializes a struct and selects fields with `only` and `except`.
    fn as_json_with(&self, options: SerializationOptions<'_>) -> Result<Value, serde_json::Error> {
        let mut value = serde_json::to_value(self)?;
        let Value::Object(object) = &mut value else {
            return Ok(value);
        };

        if let Some(only) = options.only {
            let allowed = only.iter().copied().collect::<HashSet<_>>();
            object.retain(|key, _| allowed.contains(key.as_str()));
        }
        if !options.except.is_empty() {
            let excluded = options.except.iter().copied().collect::<HashSet<_>>();
            object.retain(|key, _| !excluded.contains(key.as_str()));
        }
        Ok(value)
    }

    fn to_json_string_with(
        &self,
        options: SerializationOptions<'_>,
    ) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.as_json_with(options)?)
    }
}

impl<T: Serialize> ActiveModelSerializer for T {}
