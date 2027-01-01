use super::ModelName;

impl ModelName {
    /// Returns the original qualified model name as a string slice.
    pub fn to_s(&self) -> &str {
        &self.name
    }
}
