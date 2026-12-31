/// Numeric capabilities used by `validate_numericality_with_options`.
pub trait NumericalValue: Copy {
    fn is_finite_value(self) -> bool {
        true
    }
    fn is_integer_value(self) -> bool;
    fn parity(self) -> Option<bool>;
}
