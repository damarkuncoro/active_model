use super::SecurePassword;

impl SecurePassword {
    pub fn digest(&self) -> Option<&str> {
        self.digest.as_deref()
    }
}
