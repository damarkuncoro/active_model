use active_model_rs::prelude::{Errors, Validate};

impl Validate for super::super::Signup {
    fn validate(&self, errors: &mut Errors) {
        self.validate_password_confirmation(errors);
        Self::rules().validate(self, None, errors);
    }
}
