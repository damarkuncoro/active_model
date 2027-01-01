use super::Inflections;

impl Inflections {
    /// Registers an irregular form for one locale.
    pub fn irregular_for_locale(
        &mut self,
        locale: impl Into<String>,
        singular: impl Into<String>,
        plural: impl Into<String>,
    ) {
        let rules = self.locales.entry(locale.into()).or_default();
        let singular = singular.into();
        rules
            .irregular
            .retain(|(existing, _)| existing != &singular);
        rules.irregular.push((singular, plural.into()));
    }
}
