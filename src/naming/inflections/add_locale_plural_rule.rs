use super::Inflections;

impl Inflections {
    /// Registers a regex plural rule for one locale.
    pub fn plural_rule_for_locale(
        &mut self,
        locale: impl Into<String>,
        pattern: impl Into<String>,
        replacement: impl Into<String>,
    ) -> Result<(), regex::Error> {
        let pattern = pattern.into();
        regex::Regex::new(&pattern)?;
        self.locales
            .entry(locale.into())
            .or_default()
            .plural_rules
            .push((pattern, replacement.into()));
        Ok(())
    }
}
