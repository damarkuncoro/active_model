use active_model_rs::Errors;

impl super::super::Signup {
    pub(crate) fn validate_password_confirmation(&self, errors: &mut Errors) {
        if self.password != self.password_confirmation {
            errors.add(
                "password_confirmation",
                "confirmation",
                "does not match password",
            );
        }
    }
}
