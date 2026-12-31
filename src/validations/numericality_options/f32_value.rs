use super::NumericalValue;

impl NumericalValue for f32 {
    fn is_finite_value(self) -> bool {
        self.is_finite()
    }

    fn is_integer_value(self) -> bool {
        self.is_finite() && self.fract() == 0.0
    }

    fn parity(self) -> Option<bool> {
        if self.is_integer_value() {
            Some(self % 2.0 != 0.0)
        } else {
            None
        }
    }
}
