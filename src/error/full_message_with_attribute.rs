use super::Error;

impl Error {
    pub fn full_message_with_attribute(&self, translated_attribute: &str) -> String {
        if self.attribute == "base" {
            self.message.clone()
        } else {
            format!("{translated_attribute} {}", self.message)
        }
    }
}
