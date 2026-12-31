pub(super) fn humanize_attribute(attribute: &str) -> String {
    let normalized = attribute.replace('_', " ");
    let mut chars = normalized.chars();
    chars.next().map_or_else(String::new, |first| {
        first.to_uppercase().collect::<String>() + chars.as_str()
    })
}
