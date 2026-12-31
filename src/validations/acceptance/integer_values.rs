use super::{AcceptanceValue, ToAcceptanceValue};

macro_rules! integer_acceptance_value {
    ($($type:ty),+ $(,)?) => {
        $(
            impl ToAcceptanceValue for $type {
                fn to_acceptance_value(&self) -> AcceptanceValue {
                    AcceptanceValue::Integer(*self as i64)
                }
            }
        )+
    };
}

integer_acceptance_value!(i8, i16, i32, i64, u8, u16, u32);
