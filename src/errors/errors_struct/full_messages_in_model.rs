use super::Errors;
use crate::validations::ValidationCatalog;

impl Errors {
    /// Renders messages using model-scoped locale names with global fallback.
    pub fn full_messages_in_model(
        &self,
        locale: &str,
        model_key: &str,
        catalog: &ValidationCatalog,
    ) -> Vec<String> {
        self.errors
            .iter()
            .map(|error| {
                let name =
                    catalog.human_attribute_name_for_model(locale, model_key, &error.attribute);
                error.full_message_with_attribute(&name)
            })
            .collect()
    }
}
