use std::sync::Arc;

pub type LengthTarget<M> = Arc<dyn Fn(&M) -> usize + Send + Sync>;

/// Model dependent length bounds resolved at validation time.
pub struct DynamicLengthOptions<M> {
    pub minimum: Option<LengthTarget<M>>,
    pub maximum: Option<LengthTarget<M>>,
    pub exact: Option<LengthTarget<M>>,
    pub in_range: Option<Arc<dyn Fn(&M) -> std::ops::RangeInclusive<usize> + Send + Sync>>,
    pub exclusive_range: Option<Arc<dyn Fn(&M) -> std::ops::Range<usize> + Send + Sync>>,
    pub too_short: Option<String>,
    pub too_long: Option<String>,
    pub wrong_length: Option<String>,
    pub allow_nil: bool,
    pub allow_blank: Option<bool>,
}
