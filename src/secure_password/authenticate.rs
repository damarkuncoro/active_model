use super::SecurePassword;

impl SecurePassword {
    /// Returns whether the candidate matches the stored BCrypt digest.
    pub fn authenticate(&self, candidate: &str) -> bool {
        self.digest
            .as_deref()
            .and_then(|digest| bcrypt::verify(candidate, digest).ok())
            .unwrap_or(false)
    }
}
