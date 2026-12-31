use super::Errors;

impl Errors {
    pub fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }
}
