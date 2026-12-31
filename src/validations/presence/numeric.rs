use super::IsPresent;

macro_rules! numeric_is_present {
    ($($type:ty),+ $(,)?) => {$(
        impl IsPresent for $type {
            fn is_present(&self) -> bool { true }
        }
    )+};
}

numeric_is_present!(i8, i16, i32, i64, i128, isize, u8, u16, u32, u64, u128, usize, f32, f64);
