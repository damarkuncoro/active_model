use super::humanize::humanize;
use super::Error;

impl Error {
    pub fn full_message(&self) -> String {
        if self.attribute == "base" {
            self.message.clone()
        } else {
            let human_attr = humanize(&self.attribute);
            format!("{} {}", human_attr, self.message)
        }
    }
}
