use super::{apply_field_options::apply_field_options, ExtendedSerializationOptions};
use serde_json::Value;

pub(super) fn apply_extended_options(value: &mut Value, options: ExtendedSerializationOptions<'_>) {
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
