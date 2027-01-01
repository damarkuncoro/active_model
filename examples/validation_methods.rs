use active_model_rs::prelude::*;

#[path = "validation_methods/mod.rs"]
mod signup_validation;

active_model_rs::declare_active_model! {
    struct Profile {
        builder: ProfileBuilder,
        attributes: {
            name: String => name, set_name, AttributeKind::String, None;
            email: String => email, set_email, AttributeKind::String, None;
        },
        validations: {
            presence: ["name", "email"]
        }
    }
}

struct Signup {
    email: String,
    first_name: String,
    last_name: String,
    password: String,
    password_confirmation: String,
    age: u8,
}

struct CompanyEmailValidator;

fn main() {
    let profile = Profile::builder()
        .name("Ayu")
        .email("ayu@example.test")
        .build_validated()
        .expect("declared validates-style presence checks should pass");
    assert_eq!(profile.name().as_deref(), Some("Ayu"));

    let signup = Signup {
        email: String::from("ayu@external.test"),
        first_name: String::from("Ayu"),
        last_name: String::new(),
        password: String::from("first-secret"),
        password_confirmation: String::from("different-secret"),
        age: 17,
    };

    let errors = signup.errors();
    assert!(errors.added("password_confirmation", "confirmation"));
    assert!(errors.added("last_name", "blank"));
    assert!(errors.added("email", "invalid_domain"));

    let mut strict_errors = Errors::new();
    let strict = Signup::rules()
        .validate_strict(&signup, Some("create"), &mut strict_errors)
        .expect_err("age rule is strict");
    assert_eq!(strict.attribute, "age");
    println!("Custom, DSL, validator-object, each, and strict validations ran");
}
