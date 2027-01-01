use super::Inflections;

impl Inflections {
    /// Returns the locale and its configured fallbacks in lookup order.
    pub fn locale_chain(&self, locale: &str) -> Vec<String> {
        let mut locales = vec![locale.to_owned()];
        let mut index = 0;
        while index < locales.len() {
            if let Some(fallbacks) = self.locale_fallbacks.get(&locales[index]) {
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
