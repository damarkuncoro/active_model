use std::fmt;
use std::collections::HashMap;
use serde_json::Value;

#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Error {
    pub attribute: String,
    pub kind: String,
    pub message: String,
    pub options: HashMap<String, Value>,
}

impl Error {
    pub fn new(
        attribute: impl Into<String>,
        kind: impl Into<String>,
        message: impl Into<String>,
    ) -> Self {
        Self {
            attribute: attribute.into(),
            kind: kind.into(),
            message: message.into(),
            options: HashMap::new(),
        }
    }

    pub fn full_message(&self) -> String {
        if self.attribute == "base" {
            self.message.clone()
        } else {
            let human_attr = humanize(&self.attribute);
            format!("{} {}", human_attr, self.message)
        }
    }
}

fn humanize(s: &str) -> String {
    let mut chars = s.chars();
    match chars.next() {
        None => String::new(),
        Some(f) => f.to_uppercase().collect::<String>() + chars.as_str().replace('_', " ").as_str(),
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}", self.full_message())
    }
}
