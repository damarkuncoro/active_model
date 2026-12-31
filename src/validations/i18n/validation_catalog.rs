use std::collections::HashMap;

/// Small locale catalog for validation messages and humanized attribute names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationCatalog {
    pub(super) messages: HashMap<(String, String), String>,
    pub(super) attributes: HashMap<(String, String), String>,
}

mod attribute_name;
mod insert_attribute_name;
mod insert_message;
mod message;
mod new;
mod with_builtin_messages;
