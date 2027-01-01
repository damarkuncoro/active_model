use super::Inflections;

impl Inflections {
    /// Adds a fallback locale to try after the requested locale.
    pub fn add_locale_fallback(&mut self, locale: impl Into<String>, fallback: impl Into<String>) {
        let locale = locale.into();
        let fallback = fallback.into();
        if locale == fallback {
            return;
        }
        let fallbacks = self.locale_fallbacks.entry(locale).or_default();
        if !fallbacks.contains(&fallback) {
            fallbacks.push(fallback);
        }
    }
}
