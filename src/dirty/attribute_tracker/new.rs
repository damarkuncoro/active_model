use super::AttributeTracker;

impl<T: Clone + PartialEq> AttributeTracker<T> {
    pub fn new(val: T) -> Self {
        Self {
            current: val.clone(),
            original: val,
            is_changed: false,
        }
    }
}
