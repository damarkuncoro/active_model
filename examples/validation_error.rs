use active_model_rs::{
    validate_or_error, validate_or_error_with_context, Errors, Validate, ValidationState,
};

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
    assert_eq!(
        validate_or_error_with_context(&account, Some("create"))
            .unwrap_err()
            .errors()
            .len(),
        1
    );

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
