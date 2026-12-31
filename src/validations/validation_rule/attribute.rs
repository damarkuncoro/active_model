use super::ValidationRule;

impl<T> ValidationRule<T> {
    pub fn attribute(&self) -> &str {
        &self.attribute
    }
}
