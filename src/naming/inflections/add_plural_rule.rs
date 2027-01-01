use super::Inflections;

impl Inflections {
    /// Registers a regular-expression plural rule, with later rules taking priority.
    pub fn plural_rule(
        &mut self,
        pattern: impl Into<String>,
        replacement: impl Into<String>,
    ) -> Result<(), regex::Error> {
        let pattern = pattern.into();
        regex::Regex::new(&pattern)?;
        self.plural_rules.push((pattern, replacement.into()));
        Ok(())
    }
}
