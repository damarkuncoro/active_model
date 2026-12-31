use super::ValidationCatalog;

impl ValidationCatalog {
    /// Returns a configured attribute name or a humanized fallback.
    pub fn human_attribute_name(&self, locale: &str, attribute: &str) -> String {
        self.attribute_name(locale, attribute)
            .map(str::to_owned)
            .unwrap_or_else(|| {
                let humanized = attribute.replace(['_', '.'], " ");
                let mut characters = humanized.chars();
                characters.next().map_or_else(String::new, |first| {
                    first.to_uppercase().collect::<String>() + characters.as_str()
                })
            })
    }
}
