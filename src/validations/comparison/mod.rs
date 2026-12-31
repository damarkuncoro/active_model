use std::sync::Arc;

type Target<T, N> = Arc<dyn Fn(&T) -> N + Send + Sync>;

/// A set of comparisons applied to one model value.
#[derive(Debug)]
pub struct ComparisonOptions<'a, T> {
    pub greater_than: Option<&'a T>,
    pub greater_than_or_equal_to: Option<&'a T>,
    pub equal_to: Option<&'a T>,
    pub less_than: Option<&'a T>,
    pub less_than_or_equal_to: Option<&'a T>,
    pub other_than: Option<&'a T>,
}

/// Model dependent comparison targets, resolved each time the rule runs.
pub struct DynamicComparisonOptions<T, N> {
    pub greater_than: Option<Target<T, N>>,
    pub greater_than_or_equal_to: Option<Target<T, N>>,
    pub equal_to: Option<Target<T, N>>,
    pub less_than: Option<Target<T, N>>,
    pub less_than_or_equal_to: Option<Target<T, N>>,
    pub other_than: Option<Target<T, N>>,
}

mod default;
mod dynamic_default;
mod equal_to;
mod greater_than;
mod greater_than_or_equal_to;
mod less_than;
mod less_than_or_equal_to;
mod other_than;
mod validate_comparison;
mod validate_comparison_with_model;

pub use validate_comparison::validate_comparison;
pub use validate_comparison_with_model::validate_comparison_with_model;
