use crate::error::Error;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Errors {
    errors: Vec<Error>,
}

mod add;
mod add_raw;
mod add_with_options;
mod added;
mod attribute_names;
mod clear;
mod delete;
mod delete_kind;
mod details;
mod full_messages;
mod full_messages_for;
mod full_messages_for_in;
mod full_messages_in;
mod get;
mod group_by_attribute;
mod import;
mod inner;
mod is_empty;
mod len;
mod messages_for;
mod new;
mod on;
mod replace_messages_since;
mod to_hash;
mod where_kind;
