use active_model_rs::prelude::*;
use active_model_rs::validations;

struct Signup {
    username: String,
    adult: bool,
    events: Vec<String>,
}

impl Signup {
    fn rules() -> ValidationSet<Self> {
        let mut rules = ValidationSet::new();
        rules.add(
            ValidationRule::new("username", |signup: &Signup, errors| {
                validations::presence::validate_presence(
                    "username",
                    &signup.username,
                    errors,
                    None,
                );
            })
            .on("create")
            .when(|signup| !signup.adult),
        );
        rules.add(
            ValidationRule::new("username", |signup: &Signup, errors| {
                validations::length::validate_length(
                    "username",
                    &signup.username,
                    Some(3),
                    None,
                    None,
                    errors,
                    None,
                );
            })
            .on("update")
            .unless(|signup| signup.adult),
        );
        rules
    }
}

impl Validate for Signup {
    fn validate(&self, errors: &mut Errors) {
        self.validate_with_context(None, errors);
    }

    fn validate_with_context(&self, context: Option<&str>, errors: &mut Errors) {
        Self::rules().validate(self, context, errors);
    }
}

impl Callbacks for Signup {
    fn before_validation(&mut self) {
        self.events.push(String::from("before"));
    }

    fn after_validation(&mut self, errors: &mut Errors) {
        self.events.push(format!("after: {} errors", errors.len()));
    }
}

fn main() {
    let mut signup = Signup {
        username: String::from("al"),
        adult: false,
        events: Vec::new(),
    };

    let errors = signup.validate_with_callbacks(Some("create"));
    println!("Errors: {:?}", errors.full_messages());
    println!("Callbacks: {:?}", signup.events);

    let update_errors = signup.errors_with_context(Some("update"));
    println!("Update errors: {:?}", update_errors.full_messages());
}
