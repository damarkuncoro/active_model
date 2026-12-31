use super::ModelName;

impl ModelName {
    /// Builds a model name with explicit singular and plural inflections.
    pub fn with_inflections(name: &str, singular: &str, plural: &str) -> Self {
        let mut model = Self::new(name);
        model.singular = singular.to_owned();
        model.plural = plural.to_owned();
        model.element = singular.to_owned();
        model.collection = plural.to_owned();
        model.param_key = singular.to_owned();
        model.route_key = if singular == plural {
            format!("{plural}_index")
        } else {
            plural.to_owned()
        };
        model.singular_route_key = singular.to_owned();
        model.i18n_key = singular.to_owned();
        model
    }
}
