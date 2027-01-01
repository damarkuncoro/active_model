use super::ModelName;

impl ModelName {
    /// Returns whether the model uses the same singular and plural form.
    pub fn is_uncountable(&self) -> bool {
        self.singular == self.plural
    }
}
