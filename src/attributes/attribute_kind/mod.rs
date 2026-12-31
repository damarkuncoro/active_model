/// Built-in cast types for registered attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributeKind {
    Json,
    String,
    Integer,
    Float,
    Boolean,
    Date,
    Time,
    DateTime,
    Decimal,
    Binary,
}

mod cast;
mod display;
mod invalid;
mod parse_time;
