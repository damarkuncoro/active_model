use super::DynamicComparisonOptions;

impl<T, N> Default for DynamicComparisonOptions<T, N> {
    fn default() -> Self {
        Self {
            greater_than: None,
            greater_than_or_equal_to: None,
            equal_to: None,
            less_than: None,
            less_than_or_equal_to: None,
            other_than: None,
        }
    }
}
