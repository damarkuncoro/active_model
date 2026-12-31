use super::{AcceptanceValue, VirtualAcceptanceAttribute};

impl VirtualAcceptanceAttribute {
    pub fn assign(&mut self, value: Option<AcceptanceValue>) {
        self.0 = value;
    }
}
