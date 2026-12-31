pub(super) fn sanitize_tag_name(name: &str, dasherize: bool) -> String {
    let mut tag = name
        .chars()
        .map(|character| {
            if dasherize && character == '_' {
                '-'
            } else if character.is_ascii_alphanumeric() || matches!(character, '_' | '-' | '.') {
                character
            } else {
                '_'
            }
        })
        .collect::<String>();
    if tag.is_empty()
        || !tag
            .chars()
            .next()
            .is_some_and(|first| first.is_ascii_alphabetic() || first == '_')
    {
        tag.insert(0, '_');
    }
    tag
}
