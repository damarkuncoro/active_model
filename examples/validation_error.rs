use active_model_rs::{validate_or_error, Errors, Validate, ValidationState};

struct Account {
    email: String,
}

impl Validate for Account {
    fn validate(&self, errors: &mut Errors) {
        if !self.email.contains('@') {
            errors.add("email", "invalid", "is invalid");
        }
    }
}

fn main() {
    let account = Account {
        email: "not-an-email".to_owned(),
    };
    assert!(account.is_invalid());

    match validate_or_error(&account) {
        Ok(()) => println!("account is valid"),
        Err(error) => {
            println!("{error}");
            for message in error.errors().full_messages() {
                println!("- {message}");
            }
        }
    }
}
