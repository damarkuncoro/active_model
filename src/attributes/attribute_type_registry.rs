use crate::attributes::AttributeError;
use serde_json::Value;
use std::collections::HashMap;
use std::fmt;
use std::sync::Arc;

type CastFunction = Arc<dyn Fn(Value) -> Result<Value, String> + Send + Sync>;

/// Registry of application-defined attribute casting functions.
#[derive(Clone, Default)]
pub struct AttributeTypeRegistry {
    types: HashMap<String, CastFunction>,
}

impl AttributeTypeRegistry {
    /// Registers or replaces a custom type caster.
    pub fn register<F>(&mut self, name: impl Into<String>, cast: F)
    where
        F: Fn(Value) -> Result<Value, String> + Send + Sync + 'static,
    {
        self.types.insert(name.into(), Arc::new(cast));
    }

    pub fn contains(&self, name: &str) -> bool {
        self.types.contains_key(name)
    }

    pub(crate) fn inherit(&mut self, parent: &Self) {
        for (name, cast) in &parent.types {
            self.types
                .entry(name.clone())
                .or_insert_with(|| cast.clone());
        }
    }

    pub(crate) fn cast(
        &self,
        type_name: &str,
        attribute: &str,
        value: Value,
    ) -> Result<Value, AttributeError> {
        let cast = self
            .types
            .get(type_name)
            .ok_or_else(|| AttributeError::UnknownType {
                type_name: type_name.to_owned(),
            })?;
        cast(value).map_err(|message| AttributeError::CustomCast {
            attribute: attribute.to_owned(),
            type_name: type_name.to_owned(),
            message,
        })
    }
}

impl fmt::Debug for AttributeTypeRegistry {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AttributeTypeRegistry")
            .field("types", &self.types.keys().collect::<Vec<_>>())
            .finish()
    }
}
