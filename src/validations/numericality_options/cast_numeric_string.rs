/// Casts a numeric JSON/string input to `f64` before numerical validation.
/// Empty or non-numeric strings return `None` so callers can apply their
/// `allow_nil` / `allow_blank` policy explicitly.
pub fn cast_numeric_string(value: &str) -> Option<f64> {
    let trimmed = value.trim();
    if trimmed.is_empty() {
        return None;
    }
    trimmed
        .parse::<f64>()
        .ok()
        .filter(|number| number.is_finite())
}
