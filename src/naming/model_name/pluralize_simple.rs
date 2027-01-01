pub(super) fn pluralize_simple(singular: &str) -> String {
    const UNCOUNTABLE: [&str; 10] = [
        "equipment",
        "information",
        "rice",
        "money",
        "species",
        "series",
        "fish",
        "sheep",
        "jeans",
        "news",
    ];
    const IRREGULAR: [(&str, &str); 23] = [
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
        ("analysis", "analyses"),
        ("basis", "bases"),
        ("axis", "axes"),
        ("crisis", "crises"),
        ("thesis", "theses"),
        ("diagnosis", "diagnoses"),
        ("cactus", "cacti"),
        ("octopus", "octopi"),
        ("virus", "viri"),
        ("index", "indices"),
        ("matrix", "matrices"),
    ];

    if UNCOUNTABLE.contains(&singular) {
        singular.to_owned()
    } else if let Some((_, plural)) = IRREGULAR.iter().find(|(word, _)| *word == singular) {
        (*plural).to_owned()
    } else if IRREGULAR.iter().any(|(_, plural)| *plural == singular) {
        singular.to_owned()
    } else if singular.ends_with('y')
        && !singular
            .chars()
            .rev()
            .nth(1)
            .is_some_and(|previous| matches!(previous, 'a' | 'e' | 'i' | 'o' | 'u'))
    {
        format!("{}ies", &singular[..singular.len() - 1])
    } else if singular.ends_with('z') && !singular.ends_with("zz") {
        format!("{}zzes", &singular[..singular.len() - 1])
    } else if singular.ends_with("ch")
        || singular.ends_with("sh")
        || singular.ends_with("ss")
        || singular.ends_with("us")
        || singular.ends_with('x')
    {
        format!("{singular}es")
    } else if singular.ends_with('s') {
        singular.to_owned()
    } else if ["hero", "potato", "tomato", "echo"].contains(&singular) {
        format!("{singular}es")
    } else {
        format!("{singular}s")
    }
}
