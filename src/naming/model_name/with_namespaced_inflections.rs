use super::to_human_case::to_human_case;
use super::to_snake_case::to_snake_case;
use super::ModelName;

impl ModelName {
    /// Builds a namespaced model name with explicit singular and plural forms.
    pub fn with_namespaced_inflections(
        name: &str,
        namespace: &str,
        singular: &str,
        plural: &str,
    ) -> Self {
        let namespace_path = namespace
            .split("::")
            .filter(|component| !component.is_empty())
            .map(to_snake_case)
            .collect::<Vec<_>>()
            .join("/");
        let namespace_key = namespace_path.replace('/', "_");
        let singular_key = if namespace_key.is_empty() {
            singular.to_owned()
        } else {
            format!("{namespace_key}_{singular}")
        };
        let plural_key = if namespace_key.is_empty() {
            plural.to_owned()
        } else {
            format!("{namespace_key}_{plural}")
        };
        let collection = if namespace_path.is_empty() {
            plural.to_owned()
        } else {
            format!("{namespace_path}/{plural}")
        };
        let i18n_key = if namespace_path.is_empty() {
            singular.to_owned()
        } else {
            format!("{namespace_path}/{singular}")
        };

        Self {
            name: name.to_owned(),
            singular: singular_key,
            plural: plural_key,
            element: singular.to_owned(),
            human: to_human_case(singular),
            collection,
            param_key: singular.to_owned(),
            route_key: if singular == plural {
                format!("{plural}_index")
            } else {
                plural.to_owned()
            },
            singular_route_key: singular.to_owned(),
            i18n_key,
        }
    }
}
