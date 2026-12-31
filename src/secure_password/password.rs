use super::SecurePassword;

impl SecurePassword {
    pub fn password(&self) -> Option<&str> {
        self.password.as_deref()
    }
}
