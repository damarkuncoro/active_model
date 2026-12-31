use super::Errors;
use std::collections::HashMap;

impl Errors {
    pub fn to_hash(&self) -> HashMap<String, Vec<String>> {
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        for error in &self.errors {
            map.entry(error.attribute.clone())
                .or_default()
                .push(error.message.clone());
        }
        map
    }
}
