use super::AttributeSet;
use crate::attributes::{AttributeDefinition, AttributeKind};

impl AttributeSet {
    /// Returns the built-in kind for an attribute, if it uses one.
    pub fn type_for_attribute(&self, key: &str) -> Option<AttributeKind> {
        self.definitions
            .get(key)
            .and_then(AttributeDefinition::kind)
    }
}
