use super::Errors;

impl Errors {
    pub fn full_messages(&self) -> Vec<String> {
        self.errors.iter().map(|e| e.full_message()).collect()
    }
}
