use super::NumericalValue;

macro_rules! impl_integer_value {
    ($($number:ty),+ $(,)?) => {
        $(
            impl NumericalValue for $number {
                fn is_integer_value(self) -> bool { true }
                fn parity(self) -> Option<bool> { Some(self % 2 != 0) }
            }
        )+
    };
}

impl_integer_value!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize);
