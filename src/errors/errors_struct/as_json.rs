use super::Errors;
use serde_json::{Map, Value};

impl Errors {
    /// Returns grouped validation messages as a JSON object.
    pub fn as_json(&self, full_messages: bool) -> Value {
        let grouped = if full_messages {
            self.to_hash_with_full_messages()
        } else {
            self.to_hash()
        };
        let mut object = Map::new();
        for (attribute, messages) in grouped {
            object.insert(
                attribute,
                Value::Array(messages.into_iter().map(Value::String).collect()),
            );
        }
        Value::Object(object)
    }
}
