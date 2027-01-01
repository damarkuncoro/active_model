/// Exact decimal text value that avoids converting through binary floating point.
#[derive(Debug, Clone, PartialEq, Eq, Hash)]
pub struct DecimalValue(String);

mod as_str;
mod display;
mod from_str;
