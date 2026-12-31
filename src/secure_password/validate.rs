use super::SecurePassword;
use crate::errors::Errors;

impl SecurePassword {
    /// Adds Rails-inspired required, confirmation, challenge, and length errors.
    pub fn validate(&self, attribute: &str, digest_was: Option<&str>, errors: &mut Errors) {
        if self.digest.is_none() {
            errors.add(attribute, "blank", "can't be blank");
        }
        if let Some(challenge) = &self.challenge {
            let matches = digest_was
                .and_then(|digest| bcrypt::verify(challenge, digest).ok())
                .unwrap_or(false);
            if !matches {
                errors.add(format!("{attribute}_challenge"), "invalid", "is invalid");
            }
        }
        if self
            .password
            .as_ref()
            .is_some_and(|password| password.len() > 72)
        {
            errors.add(attribute, "password_too_long", "is too long");
        }
        if let Some(confirmation) = &self.confirmation {
            if self.password.as_deref() != Some(confirmation.as_str()) {
                errors.add(
                    format!("{attribute}_confirmation"),
                    "confirmation",
                    "doesn't match password",
                );
            }
        }
    }
}
