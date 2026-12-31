use super::SecurePassword;
use bcrypt::BcryptError;

impl SecurePassword {
    /// Hashes a non-empty password, or clears the digest when assigned `None`.
    pub fn set_password(&mut self, password: Option<&str>) -> Result<(), BcryptError> {
        match password {
            None => {
                self.password = None;
                self.digest = None;
            }
            Some("") => {}
            Some(password) => {
                self.digest = Some(bcrypt::hash(password, self.cost)?);
                self.password = Some(password.to_owned());
            }
        }
        Ok(())
    }
}
