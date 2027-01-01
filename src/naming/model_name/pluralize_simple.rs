pub(super) fn pluralize_simple(singular: &str) -> String {
    const UNCOUNTABLE: [&str; 9] = [
        "equipment",
        "information",
        "rice",
        "money",
        "species",
        "series",
        "fish",
        "sheep",
        "jeans",
    ];
    const IRREGULAR: [(&str, &str); 12] = [
        ("person", "people"),
        ("man", "men"),
        ("woman", "women"),
        ("child", "children"),
        ("sex", "sexes"),
        ("move", "moves"),
        ("zombie", "zombies"),
        ("mouse", "mice"),
        ("goose", "geese"),
        ("foot", "feet"),
        ("tooth", "teeth"),
        ("ox", "oxen"),
    ];

    if UNCOUNTABLE.contains(&singular) {
        singular.to_owned()
    } else if let Some((_, plural)) = IRREGULAR.iter().find(|(word, _)| *word == singular) {
        (*plural).to_owned()
    } else if singular.ends_with('y')
        && !singular
            .chars()
            .rev()
            .nth(1)
            .is_some_and(|previous| matches!(previous, 'a' | 'e' | 'i' | 'o' | 'u'))
    {
        format!("{}ies", &singular[..singular.len() - 1])
    } else if singular.ends_with('s')
        || singular.ends_with("ch")
        || singular.ends_with("sh")
        || singular.ends_with('x')
        || singular.ends_with('z')
    {
        format!("{singular}es")
    } else {
        format!("{singular}s")
    }
}
