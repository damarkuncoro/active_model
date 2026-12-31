use super::Errors;

impl Errors {
    pub fn on(&self, attribute: &str) -> Vec<String> {
        self.errors
            .iter()
            .filter(|e| e.attribute == attribute)
            .map(|e| e.message.clone())
            .collect()
    }
}
