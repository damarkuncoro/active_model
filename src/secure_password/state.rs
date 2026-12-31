/// BCrypt-backed password state for one password/digest pair.
///
/// The caller stores `digest()` with the model and supplies the previous digest
/// to `validate` when challenge validation is needed.
pub struct SecurePassword {
    pub(super) digest: Option<String>,
    pub(super) password: Option<String>,
    pub(super) confirmation: Option<String>,
    pub(super) challenge: Option<String>,
    pub(super) cost: u32,
}
