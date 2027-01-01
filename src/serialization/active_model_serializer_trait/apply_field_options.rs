use super::{apply_field_options_with_extra::apply_field_options_with_extra, SerializationOptions};
use serde_json::Value;

pub(super) fn apply_field_options(value: &mut Value, options: SerializationOptions<'_>) {
    apply_field_options_with_extra(value, options, &[]);
}
