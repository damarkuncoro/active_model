use super::AttributeSet;
use crate::attributes::AttributeOrigin;

impl AttributeSet {
    pub fn has_user_provided_default(&self, key: &str) -> bool {
        self.origin_for(key) == Some(AttributeOrigin::UserProvidedDefault)
    }
}
