use super::NestedXmlSerializationOptions;
use serde_json::Value;
use std::collections::HashSet;

pub(super) fn apply_nested_options(value: &mut Value, options: NestedXmlSerializationOptions<'_>) {
    if let Value::Array(items) = value {
        items
            .iter_mut()
            .for_each(|item| apply_nested_options(item, options));
        return;
    }
    let Value::Object(object) = value else {
        return;
    };

    for (name, nested_options) in options.include {
        if let Some(nested) = object.get_mut(*name) {
            apply_nested_options(nested, *nested_options);
        }
    }
    for (name, method_value) in options.methods {
        object.insert((*name).to_owned(), method_value.clone());
    }

    let included = options
        .include
        .iter()
        .map(|(name, _)| *name)
        .chain(options.methods.iter().map(|(name, _)| *name))
        .collect::<Vec<_>>();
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
