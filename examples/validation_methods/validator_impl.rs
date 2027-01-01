use active_model_rs::prelude::{Errors, ModelValidator};

impl ModelValidator<super::super::Signup> for super::super::CompanyEmailValidator {
    fn validate(&self, signup: &super::super::Signup, errors: &mut Errors) {
        if !signup.email.ends_with("@example.test") {
            errors.add("email", "invalid_domain", "must use the company domain");
        }
    }
}
