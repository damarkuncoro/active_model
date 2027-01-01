use super::SecurePassword;
use crate::errors::Errors;
use bcrypt::BcryptError;

/// Model integration contract for a `SecurePassword` state field.
pub trait SecurePasswordAccess {
    fn secure_password_state(&self) -> &SecurePassword;
    fn secure_password_state_mut(&mut self) -> &mut SecurePassword;

    fn set_password(&mut self, password: Option<&str>) -> Result<(), BcryptError> {
        self.secure_password_state_mut().set_password(password)
    }

    fn password(&self) -> Option<&str> {
        self.secure_password_state().password()
    }

    fn password_digest(&self) -> Option<&str> {
        self.secure_password_state().digest()
    }

    fn authenticate_password(&self, candidate: &str) -> bool {
        self.secure_password_state().authenticate(candidate)
    }

    fn set_password_confirmation(&mut self, confirmation: Option<&str>) {
        self.secure_password_state_mut()
            .set_confirmation(confirmation);
    }

    fn set_password_challenge(&mut self, challenge: Option<&str>) {
        self.secure_password_state_mut().set_challenge(challenge);
    }

    fn validate_password(&self, previous_digest: Option<&str>, errors: &mut Errors) {
        self.secure_password_state()
            .validate("password", previous_digest, errors);
    }
}
