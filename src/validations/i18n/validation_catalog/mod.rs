use std::collections::HashMap;

/// Small locale catalog for validation messages and translated model/attribute names.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ValidationCatalog {
    pub(super) messages: HashMap<(String, String), String>,
    pub(super) attributes: HashMap<(String, String), String>,
    pub(super) model_attributes: HashMap<(String, String, String), String>,
    pub(super) model_names: HashMap<(String, String), String>,
    pub(super) model_messages: HashMap<(String, String, String), String>,
    pub(super) attribute_messages: HashMap<(String, String, String, String), String>,
    pub(super) fallbacks: HashMap<String, Vec<String>>,
}

mod add_fallback;
mod attribute_name;
mod fallback_locales;
mod human_attribute_name;
mod human_attribute_name_for_model;
mod human_model_name;
mod insert_attribute_message;
mod insert_attribute_name;
mod insert_message;
mod insert_model_attribute_name;
mod insert_model_message;
mod insert_model_name;
mod message;
mod message_for;
mod model_attribute_name;
mod model_name;
mod new;
mod with_builtin_messages;
