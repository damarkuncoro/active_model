use std::collections::HashMap;

/// Reusable English inflection overrides for model naming.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Inflections {
    pub(super) irregular: Vec<(String, String)>,
    pub(super) uncountable: Vec<String>,
    pub(super) plural_rules: Vec<(String, String)>,
    pub(super) locales: HashMap<String, LocaleInflections>,
    pub(super) locale_fallbacks: HashMap<String, Vec<String>>,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(super) struct LocaleInflections {
    irregular: Vec<(String, String)>,
    uncountable: Vec<String>,
    plural_rules: Vec<(String, String)>,
}

mod add_irregular;
mod add_locale_fallback;
mod add_locale_irregular;
mod add_locale_plural_rule;
mod add_locale_uncountable;
mod add_plural_rule;
mod add_uncountable;
mod apply_rules;
mod locale_chain;
mod new;
mod pluralize;
mod pluralize_for_locale;
