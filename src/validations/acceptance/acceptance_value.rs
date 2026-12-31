use super::{AcceptanceValue, ToAcceptanceValue};

impl ToAcceptanceValue for AcceptanceValue {
    fn to_acceptance_value(&self) -> AcceptanceValue {
        self.clone()
    }
}
