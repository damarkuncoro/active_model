use apply_extended_options::apply_extended_options;
use apply_nested_options::apply_nested_options;
use serde::Serialize;
use serde_json::Value;

/// Field selection options for JSON serialization.
#[derive(Debug, Clone, Copy, Default)]
pub struct SerializationOptions<'a> {
    pub only: Option<&'a [&'a str]>,
    pub except: &'a [&'a str],
}

/// Extended options for nested serialized values and precomputed model methods.
#[derive(Debug, Clone, Copy, Default)]
pub struct ExtendedSerializationOptions<'a> {
    pub fields: SerializationOptions<'a>,
    /// Nested object keys and their own field filters.
    pub include: &'a [(&'a str, SerializationOptions<'a>)],
    /// Values produced by model methods, keyed by their serialized name.
    pub methods: &'a [(&'a str, Value)],
}

/// Recursive serialization options for nested objects and association arrays.
#[derive(Debug, Clone, Copy, Default)]
pub struct NestedSerializationOptions<'a> {
    pub fields: SerializationOptions<'a>,
    pub include: &'a [(&'a str, NestedSerializationOptions<'a>)],
    pub methods: &'a [(&'a str, Value)],
}

mod apply_extended_options;
mod apply_field_options;
mod apply_field_options_with_extra;
mod apply_nested_options;

pub trait ActiveModelSerializer: Serialize {
    /// Returns the model's serialized attribute map, like Rails `serializable_hash`.
    fn serializable_hash(&self) -> Result<Value, serde_json::Error> {
        self.as_json()
    }

    /// Returns the serialized attribute map after applying top-level field filters.
    fn serializable_hash_with(
        &self,
        options: SerializationOptions<'_>,
    ) -> Result<Value, serde_json::Error> {
        self.as_json_with(options)
    }

    /// Returns a serialized map with association filters and precomputed method values.
    fn serializable_hash_with_options(
        &self,
        options: ExtendedSerializationOptions<'_>,
    ) -> Result<Value, serde_json::Error> {
        self.as_json_with_options(options)
    }

    /// Returns a serialized map with recursive filters for nested objects and arrays.
    fn serializable_hash_with_nested_options(
        &self,
        options: NestedSerializationOptions<'_>,
    ) -> Result<Value, serde_json::Error> {
        self.as_json_with_nested_options(options)
    }

    /// Wraps the serialized value in an object under the requested root key.
    fn as_json_with_root(
        &self,
        root: &str,
        options: SerializationOptions<'_>,
    ) -> Result<Value, serde_json::Error> {
        let value = self.as_json_with(options)?;
        Ok(Value::Object(serde_json::Map::from_iter([(
            root.to_owned(),
            value,
        )])))
    }

    fn to_json_string_with_root(
        &self,
        root: &str,
        options: SerializationOptions<'_>,
    ) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.as_json_with_root(root, options)?)
    }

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
            let allowed = only
                .iter()
                .copied()
                .collect::<std::collections::HashSet<_>>();
            object.retain(|key, _| allowed.contains(key.as_str()));
        }
        if !options.except.is_empty() {
            let excluded = options
                .except
                .iter()
                .copied()
                .collect::<std::collections::HashSet<_>>();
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

    /// Applies top-level filters, nested filters, and caller-supplied method values.
    fn as_json_with_options(
        &self,
        options: ExtendedSerializationOptions<'_>,
    ) -> Result<Value, serde_json::Error> {
        let mut value = self.as_json_with(options.fields)?;
        apply_extended_options(&mut value, options);
        Ok(value)
    }

    fn to_json_string_with_options(
        &self,
        options: ExtendedSerializationOptions<'_>,
    ) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.as_json_with_options(options)?)
    }

    /// Serializes nested objects and arrays with recursive field filters.
    fn as_json_with_nested_options(
        &self,
        options: NestedSerializationOptions<'_>,
    ) -> Result<Value, serde_json::Error> {
        let mut value = self.as_json_with(options.fields)?;
        apply_nested_options(&mut value, options);
        Ok(value)
    }

    fn to_json_string_with_nested_options(
        &self,
        options: NestedSerializationOptions<'_>,
    ) -> Result<String, serde_json::Error> {
        serde_json::to_string(&self.as_json_with_nested_options(options)?)
    }
}

impl<T: Serialize> ActiveModelSerializer for T {}
