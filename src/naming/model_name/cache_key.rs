use super::ModelName;

impl ModelName {
    /// Returns the collection key used as the model naming cache key.
    pub fn cache_key(&self) -> &str {
        &self.collection
    }
}
