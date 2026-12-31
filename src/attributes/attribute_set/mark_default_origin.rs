use super::AttributeSet;
use crate::attributes::AttributeOrigin;

impl AttributeSet {
    pub(super) fn mark_default_origin(&mut self, key: &str, origin: AttributeOrigin) {
        self.origins.insert(key.to_owned(), origin);
        self.original_origins.insert(key.to_owned(), origin);
    }
}
