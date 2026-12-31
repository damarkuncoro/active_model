use super::SecurePassword;
use bcrypt::DEFAULT_COST;

impl SecurePassword {
    pub fn new() -> Self {
        Self {
            digest: None,
            password: None,
            confirmation: None,
            challenge: None,
            cost: DEFAULT_COST,
        }
    }
}

impl Default for SecurePassword {
    fn default() -> Self {
        Self::new()
    }
}
