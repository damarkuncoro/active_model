/// Rails-inspired length constraint and per-check message options.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct LengthOptions {
    pub minimum: Option<usize>,
    pub maximum: Option<usize>,
    pub exact: Option<usize>,
    /// Inclusive equivalent of Rails `in` / `within`.
    pub in_range: Option<std::ops::RangeInclusive<usize>>,
    /// Exclusive-end range, such as `5..10`.
    pub exclusive_range: Option<std::ops::Range<usize>>,
    pub too_short: Option<String>,
    pub too_long: Option<String>,
    pub wrong_length: Option<String>,
    pub allow_nil: bool,
    pub allow_blank: Option<bool>,
}
