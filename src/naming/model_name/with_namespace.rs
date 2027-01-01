use super::pluralize_simple::pluralize_simple;
use super::to_human_case::to_human_case;
use super::to_snake_case::to_snake_case;
use super::ModelName;

impl ModelName {
    /// Builds Rails-style naming keys for a qualified model inside a namespace.
    pub fn with_namespace(name: &str, namespace: &str) -> Self {
        let components = name.split("::").collect::<Vec<_>>();
        let element_name = components.last().copied().unwrap_or(name);
        let element = to_snake_case(element_name);
        let namespace_path = namespace
            .split("::")
            .filter(|component| !component.is_empty())
            .map(to_snake_case)
            .collect::<Vec<_>>()
            .join("/");
        let singular = components
            .iter()
            .map(|component| to_snake_case(component))
            .collect::<Vec<_>>()
            .join("_");
        let plural = pluralize_simple(&singular);
        let collection = if namespace_path.is_empty() {
            plural.clone()
        } else {
            format!("{namespace_path}/{}", pluralize_simple(&element))
        };
        let route_key = pluralize_simple(&element);

        Self {
            name: name.to_owned(),
            singular,
            plural,
            element: element.clone(),
            human: to_human_case(element_name),
            collection,
            param_key: element.clone(),
            route_key,
            singular_route_key: element,
            i18n_key: components
                .iter()
                .map(|component| to_snake_case(component))
                .collect::<Vec<_>>()
                .join("/"),
        }
    }
}
