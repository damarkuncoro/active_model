use super::XmlSerializationOptions;
use serde_json::Value;
use std::collections::HashSet;

pub(super) fn filter_fields(value: &mut Value, options: XmlSerializationOptions<'_>) {
    let Value::Object(object) = value else {
        return;
    };
    if let Some(only) = options.only {
        let allowed = only.iter().copied().collect::<HashSet<_>>();
        object.retain(|key, _| allowed.contains(key.as_str()));
    }
    if !options.except.is_empty() {
        let excluded = options.except.iter().copied().collect::<HashSet<_>>();
        object.retain(|key, _| !excluded.contains(key.as_str()));
    }
}
