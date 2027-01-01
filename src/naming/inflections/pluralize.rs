use super::{apply_rules::apply_rules, Inflections};
use crate::naming::ModelName;

impl Inflections {
    /// Pluralizes a name using registered rules and the built-in English rules.
    pub fn pluralize(&self, singular: &str) -> String {
        if let Some(plural) = apply_rules(
            &self.irregular,
            &self.uncountable,
            &self.plural_rules,
            singular,
        ) {
            return plural;
        }
        ModelName::new(singular).plural
    }
}
