/// BCrypt-backed password state for one password/digest pair.
///
/// The caller stores `digest()` with the model and supplies the previous digest
/// to `validate` when challenge validation is needed.
pub struct SecurePassword {
    digest: Option<String>,
    password: Option<String>,
    confirmation: Option<String>,
    challenge: Option<String>,
    cost: u32,
}

#[path = "authenticate.rs"]
mod authenticate;
#[path = "challenge.rs"]
mod challenge;
#[path = "confirmation.rs"]
mod confirmation;
#[path = "digest.rs"]
mod digest;
#[path = "new.rs"]
mod new;
#[path = "password.rs"]
mod password;
#[path = "salt.rs"]
mod salt;
#[path = "set_password.rs"]
mod set_password;
#[path = "validate.rs"]
mod validate;
#[path = "with_cost.rs"]
mod with_cost;
