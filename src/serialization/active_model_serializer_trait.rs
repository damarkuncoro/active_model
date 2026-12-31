use serde::Serialize;
use serde_json::Value;
use std::collections::HashSet;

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

fn apply_nested_options(value: &mut Value, options: NestedSerializationOptions<'_>) {
    match value {
        Value::Object(object) => {
            for (name, nested_options) in options.include {
                if let Some(nested) = object.get_mut(*name) {
                    apply_nested_options(nested, *nested_options);
                }
            }
            for (name, method_value) in options.methods {
                object.insert((*name).to_owned(), method_value.clone());
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| apply_nested_options(item, options)),
        _ => {}
    }
    let included = options
        .include
        .iter()
        .map(|(name, _)| *name)
        .chain(options.methods.iter().map(|(name, _)| *name))
        .collect::<Vec<_>>();
    apply_field_options_with_extra(value, options.fields, &included);
}

fn apply_extended_options(value: &mut Value, options: ExtendedSerializationOptions<'_>) {
    if let Value::Object(object) = value {
        for (name, nested_options) in options.include {
            if let Some(nested) = object.get_mut(*name) {
                apply_field_options(nested, *nested_options);
            }
        }
        for (name, method_value) in options.methods {
            object.insert((*name).to_owned(), method_value.clone());
        }
    }
}

fn apply_field_options(value: &mut Value, options: SerializationOptions<'_>) {
    apply_field_options_with_extra(value, options, &[]);
}

fn apply_field_options_with_extra(
    value: &mut Value,
    options: SerializationOptions<'_>,
    included: &[&str],
) {
    match value {
        Value::Object(object) => {
            if let Some(only) = options.only {
                let allowed = only
                    .iter()
                    .copied()
                    .chain(included.iter().copied())
                    .collect::<HashSet<_>>();
                object.retain(|key, _| allowed.contains(key.as_str()));
            }
            if !options.except.is_empty() {
                let excluded = options
                    .except
                    .iter()
                    .copied()
                    .filter(|key| !included.contains(key))
                    .collect::<HashSet<_>>();
                object.retain(|key, _| !excluded.contains(key.as_str()));
            }
        }
        Value::Array(items) => items
            .iter_mut()
            .for_each(|item| apply_field_options_with_extra(item, options, included)),
        _ => {}
    }
}

impl<T: Serialize> ActiveModelSerializer for T {}
