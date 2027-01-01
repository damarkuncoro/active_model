use super::SerializationOptions;
use serde_json::Value;
use std::collections::HashSet;

pub(super) fn apply_field_options_with_extra(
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
