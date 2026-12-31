use super::AttributeSet;
use crate::attributes::AttributeOrigin;

impl AttributeSet {
    pub fn was_user_provided(&self, key: &str) -> bool {
        self.origin_for(key) == Some(AttributeOrigin::UserAssigned)
    }
}
