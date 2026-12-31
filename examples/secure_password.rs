use active_model_rs::{Errors, SecurePassword};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // Cost 4 keeps this runnable example quick; production should use a measured cost.
    let mut credential = SecurePassword::with_cost(4);
    credential.set_password(Some("correct horse battery staple"))?;
    let persisted_digest = credential.digest().unwrap().to_owned();
    assert!(credential.authenticate("correct horse battery staple"));
    assert!(!credential.authenticate("wrong password"));

    credential.set_confirmation(Some("correct horse battery staple"));
    credential.set_challenge(Some("correct horse battery staple"));
    let mut errors = Errors::new();
    credential.validate("password", Some(&persisted_digest), &mut errors);
    assert!(errors.is_empty());
    println!("BCrypt digest: {}", credential.digest().unwrap());
    Ok(())
}
