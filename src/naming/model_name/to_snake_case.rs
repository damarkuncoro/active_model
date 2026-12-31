pub(super) fn to_snake_case(name: &str) -> String {
    let characters = name.chars().collect::<Vec<_>>();
    let mut result = String::new();

    for (index, character) in characters.iter().copied().enumerate() {
        if character.is_uppercase() {
            let previous = index
                .checked_sub(1)
                .and_then(|previous| characters.get(previous));
            let next = characters.get(index + 1);
            let starts_word = previous.is_some_and(|previous| {
                previous.is_lowercase()
                    || previous.is_ascii_digit()
                    || (previous.is_uppercase() && next.is_some_and(|next| next.is_lowercase()))
            });
            if starts_word && !result.ends_with('_') {
                result.push('_');
            }
            result.extend(character.to_lowercase());
        } else {
            result.push(character);
        }
    }

    result
}
