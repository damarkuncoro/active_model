use super::SecurePassword;

impl SecurePassword {
    pub fn set_challenge(&mut self, challenge: Option<&str>) {
        self.challenge = challenge.map(str::to_owned);
    }
}
