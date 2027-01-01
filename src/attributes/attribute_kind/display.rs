use super::AttributeKind;
use std::fmt;

impl fmt::Display for AttributeKind {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        let name = match self {
            Self::Json => "JSON",
            Self::String => "string",
            Self::Integer => "integer",
            Self::IntegerWithLimit(_) => "integer",
            Self::Float => "float",
            Self::Boolean => "boolean",
            Self::Date => "date",
            Self::Time => "time",
            Self::DateTime => "datetime",
            Self::Decimal => "decimal",
            Self::Binary => "binary",
        };
        formatter.write_str(name)
    }
}
