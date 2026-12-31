use active_model_rs::prelude::*;
use active_model_rs::validations;

struct Signup {
    username: String,
    email: String,
    age: u32,
    terms_accepted: bool,
}

impl Validate for Signup {
    fn validate(&self, errors: &mut Errors) {
        validations::presence::validate_presence("username", &self.username, errors, None);
        validations::length::validate_length(
            "username",
            &self.username,
            Some(3),
            Some(24),
            None,
            errors,
            None,
        );
        validations::format::validate_format(
            "email",
            &self.email,
            r"^[^@\s]+@[^@\s]+$",
            errors,
            None,
        );
        validations::numericality_options::validate_numericality_with_options(
            "age",
            self.age,
            NumericalityOptions {
                greater_than_or_equal_to: Some(18),
                only_integer: true,
                ..Default::default()
            },
            errors,
            None,
        );
        validations::acceptance::validate_checkbox_acceptance(
            "terms_accepted",
            Some(&self.terms_accepted),
            errors,
            None,
        );
    }
}

fn main() {
    let signup = Signup {
        username: "al".into(),
        email: "invalid".into(),
        age: 16,
        terms_accepted: false,
    };

    for message in signup.errors().full_messages() {
        println!("- {message}");
    }
}
