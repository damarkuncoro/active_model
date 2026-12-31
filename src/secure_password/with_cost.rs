use super::SecurePassword;

impl SecurePassword {
    /// Creates password state with a chosen BCrypt cost (minimum cost is 4).
    pub fn with_cost(cost: u32) -> Self {
        Self {
            cost,
            ..Self::new()
        }
    }
}
