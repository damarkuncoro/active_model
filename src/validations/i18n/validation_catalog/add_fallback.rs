use super::ValidationCatalog;

impl ValidationCatalog {
    /// Adds a locale to try when the requested locale has no matching entry.
    pub fn add_fallback(&mut self, locale: impl Into<String>, fallback: impl Into<String>) {
        let locale = locale.into();
        let fallback = fallback.into();
        if locale == fallback {
            return;
        }

        let fallbacks = self.fallbacks.entry(locale).or_default();
        if !fallbacks.contains(&fallback) {
            fallbacks.push(fallback);
        }
    }
}
