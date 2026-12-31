/// Additional Rails-style rules for numerical validation.
#[derive(Debug, Clone, Copy)]
pub struct NumericalityOptions<T> {
    pub greater_than: Option<T>,
    pub greater_than_or_equal_to: Option<T>,
    pub equal_to: Option<T>,
    pub less_than: Option<T>,
    pub less_than_or_equal_to: Option<T>,
    pub other_than: Option<T>,
    pub in_range: Option<(T, T)>,
    pub exclusive_range: Option<(T, T)>,
    pub only_integer: bool,
    pub only_numeric: bool,
    pub odd: bool,
    pub even: bool,
}
