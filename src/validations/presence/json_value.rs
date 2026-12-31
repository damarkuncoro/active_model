use super::IsPresent;

impl IsPresent for serde_json::Value {
    fn is_present(&self) -> bool {
        match self {
            Self::Null | Self::Bool(false) => false,
            Self::String(value) => !value.trim().is_empty(),
            Self::Array(values) => !values.is_empty(),
            Self::Object(values) => !values.is_empty(),
            Self::Bool(true) | Self::Number(_) => true,
        }
    }
}
