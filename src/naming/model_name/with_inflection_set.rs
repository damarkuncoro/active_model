use super::ModelName;
use crate::naming::Inflections;

impl ModelName {
    /// Builds naming keys with a reusable custom inflection set.
    pub fn with_inflection_set(name: &str, inflections: &Inflections) -> Self {
        let mut model = Self::new(name);
        let plural = inflections.pluralize(&model.singular);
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
