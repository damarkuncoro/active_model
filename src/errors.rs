use crate::error::Error;
use std::collections::HashMap;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct Errors {
    errors: Vec<Error>,
}

impl Errors {
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }

    pub fn add(&mut self, attribute: impl Into<String>, kind: impl Into<String>, message: impl Into<String>) {
        self.errors.push(Error::new(attribute, kind, message));
    }

    pub fn add_raw(&mut self, error: Error) {
        self.errors.push(error);
    }

    pub fn get(&self, attribute: &str) -> Vec<&Error> {
        self.errors.iter().filter(|e| e.attribute == attribute).collect()
    }

    pub fn on(&self, attribute: &str) -> Vec<String> {
        self.errors
            .iter()
            .filter(|e| e.attribute == attribute)
            .map(|e| e.message.clone())
            .collect()
    }

    pub fn full_messages(&self) -> Vec<String> {
        self.errors.iter().map(|e| e.full_message()).collect()
    }

    pub fn is_empty(&self) -> bool {
        self.errors.is_empty()
    }

    pub fn len(&self) -> usize {
        self.errors.len()
    }

    pub fn clear(&mut self) {
        self.errors.clear();
    }

    pub fn to_hash(&self) -> HashMap<String, Vec<String>> {
        let mut map: HashMap<String, Vec<String>> = HashMap::new();
        for error in &self.errors {
            map.entry(error.attribute.clone())
                .or_default()
                .push(error.message.clone());
        }
        map
    }

    pub fn inner(&self) -> &[Error] {
        &self.errors
    }
}
