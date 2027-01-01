use super::{
    apply_field_options_with_extra::apply_field_options_with_extra, NestedSerializationOptions,
};
use serde_json::Value;

pub(super) fn apply_nested_options(value: &mut Value, options: NestedSerializationOptions<'_>) {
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
