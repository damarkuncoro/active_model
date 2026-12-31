use super::ConfirmationAttribute;

impl ConfirmationAttribute {
    pub fn assign(&mut self, value: Option<String>) {
        self.0 = value;
    }
}
