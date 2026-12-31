use std::fmt;
use std::str::FromStr;

/// Exact decimal text value that avoids converting through binary floating point.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DecimalValue(String);

impl DecimalValue {
    pub fn as_str(&self) -> &str {
        &self.0
    }
}

impl FromStr for DecimalValue {
    type Err = &'static str;

    fn from_str(value: &str) -> Result<Self, Self::Err> {
        let value = value.trim();
        let unsigned = value.strip_prefix(['-', '+']).unwrap_or(value);
        let mut parts = unsigned.split('.');
        let whole = parts.next().unwrap_or_default();
        let fraction = parts.next();
        if whole.is_empty()
            || !whole.chars().all(|character| character.is_ascii_digit())
            || fraction.is_some_and(|digits| {
                digits.is_empty() || !digits.chars().all(|character| character.is_ascii_digit())
            })
            || parts.next().is_some()
        {
            return Err("expected a decimal number");
        }
        Ok(Self(value.to_owned()))
    }
}

impl fmt::Display for DecimalValue {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str(&self.0)
    }
}
