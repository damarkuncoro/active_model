use super::to_snake_case::to_snake_case;

pub(super) fn to_human_case(name: &str) -> String {
    let snake = to_snake_case(name);
    let mut characters = snake.chars();
    match characters.next() {
        None => String::new(),
        Some(first) => {
            first.to_uppercase().collect::<String>()
                + characters.as_str().replace('_', " ").as_str()
        }
    }
}
