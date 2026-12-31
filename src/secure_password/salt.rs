use super::SecurePassword;

impl SecurePassword {
    /// Returns BCrypt's encoded salt prefix for the current digest.
    pub fn salt(&self) -> Option<&str> {
        self.digest.as_deref().and_then(|digest| digest.get(..29))
    }
}
