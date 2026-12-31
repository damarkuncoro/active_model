use super::{AcceptanceValue, VirtualAcceptanceAttribute};

impl VirtualAcceptanceAttribute {
    pub fn is_accepted(&self) -> bool {
        self.0.as_ref().is_some_and(|value| {
            value == &AcceptanceValue::Bool(true)
                || value == &AcceptanceValue::String("1".to_owned())
        })
    }
}
