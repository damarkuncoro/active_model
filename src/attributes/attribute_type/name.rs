use super::AttributeType;
use crate::attributes::AttributeKind;

impl AttributeType {
    pub fn name(&self) -> &str {
        match self {
            Self::BuiltIn(kind) => match kind {
                AttributeKind::Json => "json",
                AttributeKind::String => "string",
                AttributeKind::Integer => "integer",
                AttributeKind::IntegerWithLimit(_) => "integer",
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
}
