use super::{AcceptanceValue, ToAcceptanceValue};

impl ToAcceptanceValue for String {
    fn to_acceptance_value(&self) -> AcceptanceValue {
        AcceptanceValue::String(self.clone())
    }
}
