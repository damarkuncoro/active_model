use super::AttributeSet;
use crate::attributes::AttributeOrigin;

impl AttributeSet {
    /// Returns the origin of the current value for an attribute.
    pub fn origin_for(&self, key: &str) -> Option<AttributeOrigin> {
        self.origins.get(key).copied()
    }
}
