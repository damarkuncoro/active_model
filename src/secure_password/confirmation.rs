use super::SecurePassword;

impl SecurePassword {
    pub fn set_confirmation(&mut self, confirmation: Option<&str>) {
        self.confirmation = confirmation.map(str::to_owned);
    }
}
