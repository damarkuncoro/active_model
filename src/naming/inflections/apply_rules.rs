pub(super) fn apply_rules(
    irregular: &[(String, String)],
    uncountable: &[String],
    plural_rules: &[(String, String)],
    word: &str,
) -> Option<String> {
    if uncountable.iter().any(|uncountable| uncountable == word) {
        return Some(word.to_owned());
    }
    if let Some((_, plural)) = irregular.iter().find(|(singular, _)| singular == word) {
        return Some(plural.clone());
    }
    if irregular.iter().any(|(_, plural)| plural == word) {
        return Some(word.to_owned());
    }
    for (pattern, replacement) in plural_rules.iter().rev() {
        let rule = regex::Regex::new(pattern)
            .expect("plural rules are validated when they are registered");
        if rule.is_match(word) {
            return Some(rule.replace(word, replacement.as_str()).into_owned());
        }
    }
    None
}
