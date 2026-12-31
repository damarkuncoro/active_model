use crate::attributes::AttributeKind;

/// Identifies a built-in or application-defined attribute type.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AttributeType {
    BuiltIn(AttributeKind),
    Custom(String),
}

impl AttributeType {
    pub fn name(&self) -> &str {
        match self {
            Self::BuiltIn(kind) => match kind {
                AttributeKind::Json => "json",
                AttributeKind::String => "string",
                AttributeKind::Integer => "integer",
                AttributeKind::Float => "float",
                AttributeKind::Boolean => "boolean",
                AttributeKind::Date => "date",
                AttributeKind::Time => "time",
                AttributeKind::DateTime => "datetime",
                AttributeKind::Decimal => "decimal",
                AttributeKind::Binary => "binary",
            },
            Self::Custom(name) => name,
        }
    }

    pub fn kind(&self) -> Option<AttributeKind> {
        match self {
            Self::BuiltIn(kind) => Some(*kind),
            Self::Custom(_) => None,
        }
    }
}
