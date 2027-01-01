use super::{apply_rules::apply_rules, Inflections};

impl Inflections {
    /// Applies locale-specific rules first, then shared and built-in English rules.
    pub fn pluralize_for_locale(&self, locale: &str, word: &str) -> String {
        for locale in self.locale_chain(locale) {
            if let Some(rules) = self.locales.get(&locale) {
                if let Some(plural) = apply_rules(
                    &rules.irregular,
                    &rules.uncountable,
                    &rules.plural_rules,
                    word,
                ) {
                    return plural;
                }
            }
        }
        self.pluralize(word)
    }
}
