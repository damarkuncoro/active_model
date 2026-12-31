use super::ConfirmationAttribute;

impl ConfirmationAttribute {
    pub fn value(&self) -> Option<&str> {
        self.0.as_deref()
    }
}
