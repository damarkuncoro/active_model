#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ModelName {
    pub name: String,
    pub singular: String,
    pub plural: String,
    pub element: String,
    pub human: String,
    pub collection: String,
    pub param_key: String,
    pub route_key: String,
    pub singular_route_key: String,
    pub i18n_key: String,
}

mod to_human_case;
mod to_snake_case;
mod with_inflections;

use to_human_case::to_human_case;
use to_snake_case::to_snake_case;

impl ModelName {
    pub fn new(name: &str) -> Self {
        let snake = to_snake_case(name);
        let plural = if snake.ends_with('y') {
            format!("{}ies", &snake[..snake.len() - 1])
        } else if snake.ends_with('s') || snake.ends_with("ch") || snake.ends_with("sh") {
            format!("{}es", snake)
        } else {
            format!("{}s", snake)
        };

        let human = to_human_case(name);

        Self {
            name: name.to_string(),
            singular: snake.clone(),
            plural: plural.clone(),
            element: snake.clone(),
            human,
            collection: plural.clone(),
            param_key: snake.clone(),
            route_key: plural.clone(),
            singular_route_key: snake.clone(),
            i18n_key: snake,
        }
    }
}
