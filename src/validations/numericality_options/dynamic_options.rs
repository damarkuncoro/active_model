use std::sync::Arc;

pub type NumericTarget<T, N> = Arc<dyn Fn(&T) -> N + Send + Sync>;

/// Numericality options whose numeric targets are resolved from the model.
pub struct DynamicNumericalityOptions<T, N> {
    pub greater_than: Option<NumericTarget<T, N>>,
    pub greater_than_or_equal_to: Option<NumericTarget<T, N>>,
    pub equal_to: Option<NumericTarget<T, N>>,
    pub less_than: Option<NumericTarget<T, N>>,
    pub less_than_or_equal_to: Option<NumericTarget<T, N>>,
    pub other_than: Option<NumericTarget<T, N>>,
    pub in_range: Option<Arc<dyn Fn(&T) -> (N, N) + Send + Sync>>,
    pub exclusive_range: Option<Arc<dyn Fn(&T) -> (N, N) + Send + Sync>>,
    pub only_integer: bool,
    pub dynamic_only_integer: Option<Arc<dyn Fn(&T) -> bool + Send + Sync>>,
    pub odd: bool,
    pub even: bool,
}
