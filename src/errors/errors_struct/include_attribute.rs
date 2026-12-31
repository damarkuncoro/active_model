use super::Errors;

impl Errors {
    pub fn include_attribute(&self, attribute: &str) -> bool {
        self.errors.iter().any(|error| error.attribute == attribute)
    }
}
