use active_model_rs::{declare_secure_password, Errors, SecurePassword, SecurePasswordAccess};

struct Account {
    password_state: SecurePassword,
}

declare_secure_password!(Account, password_state);

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Cost 4 keeps this runnable example quick; production should use a measured cost.
    let mut account = Account {
        password_state: SecurePassword::with_cost(4),
    };
    account.set_password(Some("correct horse battery staple"))?;
    let persisted_digest = account.password_digest().unwrap().to_owned();
    assert!(account.authenticate_password("correct horse battery staple"));
    assert!(!account.authenticate_password("wrong password"));

    account.set_password_confirmation(Some("correct horse battery staple"));
    account.set_password_challenge(Some("correct horse battery staple"));
    let mut errors = Errors::new();
    account.validate_password(Some(&persisted_digest), &mut errors);
    assert!(errors.is_empty());
    println!("BCrypt digest: {}", account.password_digest().unwrap());
    Ok(())
}
