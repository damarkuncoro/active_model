use super::Inflections;

impl Inflections {
    /// Registers an uncountable word for one locale.
    pub fn uncountable_for_locale(&mut self, locale: impl Into<String>, word: impl Into<String>) {
        let rules = self.locales.entry(locale.into()).or_default();
        let word = word.into();
        if !rules.uncountable.contains(&word) {
            rules.uncountable.push(word);
        }
    }
}
