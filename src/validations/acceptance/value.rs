use super::{AcceptanceValue, VirtualAcceptanceAttribute};

impl VirtualAcceptanceAttribute {
    pub fn value(&self) -> Option<&AcceptanceValue> {
        self.0.as_ref()
    }
}
