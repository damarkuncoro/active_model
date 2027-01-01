use super::ValidationCatalog;

impl ValidationCatalog {
    /// Returns the requested locale followed by configured fallbacks in order.
    pub fn fallback_locales(&self, locale: &str) -> Vec<String> {
        let mut locales = vec![locale.to_owned()];
        let mut index = 0;
        while index < locales.len() {
            if let Some(fallbacks) = self.fallbacks.get(&locales[index]) {
                for fallback in fallbacks {
                    if !locales.contains(fallback) {
                        locales.push(fallback.clone());
                    }
                }
            }
            index += 1;
        }
        locales
    }
}
