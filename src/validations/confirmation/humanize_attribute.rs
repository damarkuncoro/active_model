pub(super) fn humanize_attribute(attribute: &str) -> String {
    let normalized = attribute.replace('_', " ");
    let mut characters = normalized.chars();
    characters.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + characters.as_str()
    })
}
