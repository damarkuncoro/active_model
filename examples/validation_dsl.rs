use active_model_rs::{ActiveModelApi, AttributeKind, AttributeSet, Validate};
use serde_json::{json, Map};

struct Signup {
    attributes: AttributeSet,
}

active_model_rs::declare_model_attributes!(Signup, {
    email: String => email, set_email, AttributeKind::String, None;
    honeypot: String => honeypot, set_honeypot, AttributeKind::String, None;
});

active_model_rs::declare_model_validations!(Signup, {
    presence: ["email"],
    absence: ["honeypot"]
});

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let valid_input = Map::from_iter([
        (String::from("email"), json!("ayu@example.test")),
        (String::from("honeypot"), json!("")),
    ]);
    let valid = Signup::from_attributes(Some(&valid_input))?;
    assert!(valid.is_valid());

    let invalid_input = Map::from_iter([
        (String::from("email"), json!("")),
        (String::from("honeypot"), json!("automated submission")),
    ]);
    let invalid = Signup::from_attributes(Some(&invalid_input))?;
    let errors = invalid.errors();
    assert_eq!(errors.len(), 2);
    println!("Validation DSL caught {} errors", errors.len());
    Ok(())
}
