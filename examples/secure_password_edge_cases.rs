use active_model_rs::{Errors, SecurePassword};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut password = SecurePassword::with_cost(4);
    password.set_password(Some("old password"))?;
    let old_digest = password.digest().unwrap().to_owned();
    password.set_password(Some("new password"))?;
    let new_digest = password.digest().unwrap().to_owned();

    password.set_confirmation(Some("different confirmation"));
    password.set_challenge(Some("wrong challenge"));
    let mut invalid_errors = Errors::new();
    password.validate("password", Some(&old_digest), &mut invalid_errors);
    assert!(invalid_errors.added("password_confirmation", "confirmation"));
    assert!(invalid_errors.added("password_challenge", "invalid"));

    password.set_password(Some(""))?;
    assert_eq!(password.digest(), Some(new_digest.as_str()));
    assert_eq!(password.password(), Some("new password"));

    password.set_password(Some(&"x".repeat(73)))?;
    let mut long_errors = Errors::new();
    password.validate("password", Some(&old_digest), &mut long_errors);
    assert!(long_errors.added("password", "password_too_long"));

    password.set_password(None)?;
    assert!(password.digest().is_none());
    assert!(!password.authenticate("new password"));
    let mut missing_errors = Errors::new();
    password.validate("password", None, &mut missing_errors);
    assert!(missing_errors.added("password", "blank"));
    println!(
        "Password edge validations produced {} errors",
        invalid_errors.len()
    );
    Ok(())
}
