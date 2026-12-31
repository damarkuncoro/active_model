use super::{AcceptanceValue, ToAcceptanceValue};

impl ToAcceptanceValue for str {
    fn to_acceptance_value(&self) -> AcceptanceValue {
        AcceptanceValue::String(self.to_owned())
    }
}
