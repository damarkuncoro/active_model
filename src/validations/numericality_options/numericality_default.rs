use super::NumericalityOptions;

impl<T> Default for NumericalityOptions<T> {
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
            only_numeric: false,
            odd: false,
            even: false,
        }
    }
}
