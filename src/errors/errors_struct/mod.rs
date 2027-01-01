use crate::error::Error;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Errors {
    errors: Vec<Error>,
}

mod add;
mod add_raw;
mod add_with_options;
mod added;
mod added_message;
mod added_with_options;
mod as_json;
mod attribute_names;
mod clear;
mod deduplicate;
mod delete;
mod delete_kind;
mod details;
mod full_messages;
mod full_messages_for;
mod full_messages_for_in;
mod full_messages_in;
mod full_messages_in_model;
mod get;
mod group_by_attribute;
mod import;
mod include_attribute;
mod inner;
mod into_iterator;
mod into_mut_iterator;
mod into_owned_iterator;
mod is_empty;
mod iter;
mod len;
mod messages;
mod messages_for;
mod new;
mod on;
mod replace_messages_since;
mod size;
mod strictly_added_with_options;
mod to_a;
mod to_hash;
mod to_hash_with_full_messages;
mod where_error;
mod where_kind;
mod where_options;
