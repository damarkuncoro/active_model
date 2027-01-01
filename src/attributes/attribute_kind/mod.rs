/// Built-in cast types for registered attributes.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum AttributeKind {
    Json,
    String,
    Integer,
    /// Signed integer constrained to a storage width between one and eight bytes.
    IntegerWithLimit(u8),
    Float,
    Boolean,
    Date,
    Time,
    DateTime,
    Decimal,
    Binary,
}

impl AttributeKind {
    /// Creates an integer attribute with a signed storage width in bytes.
    ///
    /// Valid widths are 1 through 8 bytes. Invalid widths are reported when
    /// the attribute is cast or registered with a value.
    pub const fn integer_with_limit(limit_bytes: u8) -> Self {
        Self::IntegerWithLimit(limit_bytes)
    }
}

mod cast;
mod display;
mod invalid;
mod parse_datetime;
mod parse_time;
