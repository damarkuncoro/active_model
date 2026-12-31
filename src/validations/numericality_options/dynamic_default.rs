use super::DynamicNumericalityOptions;

impl<T, N> Default for DynamicNumericalityOptions<T, N> {
    fn default() -> Self {
        Self {
            greater_than: None,
            greater_than_or_equal_to: None,
            equal_to: None,
            less_than: None,
            less_than_or_equal_to: None,
            other_than: None,
            in_range: None,
            exclusive_range: None,
            only_integer: false,
            dynamic_only_integer: None,
            odd: false,
            even: false,
        }
    }
}
