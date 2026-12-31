use super::{AcceptanceValue, ToAcceptanceValue};

impl ToAcceptanceValue for bool {
    fn to_acceptance_value(&self) -> AcceptanceValue {
        AcceptanceValue::Bool(*self)
    }
}
