pub(super) fn humanize(attribute: &str) -> String {
    let mut characters = attribute.chars();
    match characters.next() {
        None => String::new(),
        Some(first) => {
            first.to_uppercase().collect::<String>()
                + characters.as_str().replace('_', " ").as_str()
        }
    }
}
