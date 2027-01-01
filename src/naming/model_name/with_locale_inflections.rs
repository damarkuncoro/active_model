use super::ModelName;
use crate::naming::Inflections;

impl ModelName {
    /// Builds naming keys using locale-specific, then shared inflection rules.
    pub fn with_locale_inflections(name: &str, locale: &str, inflections: &Inflections) -> Self {
        let mut model = Self::new(name);
        let plural = inflections.pluralize_for_locale(locale, &model.singular);
        model.plural = plural.clone();
        model.collection = plural.clone();
        model.route_key = if plural == model.singular {
            format!("{plural}_index")
        } else {
            plural
        };
        model
    }
}
