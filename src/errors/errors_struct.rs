use crate::error::Error;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Errors {
    errors: Vec<Error>,
}

mod add;
mod add_raw;
mod added;
mod attribute_names;
mod clear;
mod delete;
mod full_messages;
mod full_messages_for;
mod get;
mod inner;
mod is_empty;
mod len;
mod new;
mod on;
mod replace_messages_since;
mod to_hash;
mod where_kind;
