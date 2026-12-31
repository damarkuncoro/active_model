use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn model_attribute_name(
        &self,
        locale: &str,
        model_key: &str,
        attribute: &str,
    ) -> Option<&str> {
        self.model_attributes
            .get(&(
                locale.to_owned(),
                model_key.to_owned(),
                attribute.to_owned(),
            ))
            .map(String::as_str)
    }
}
