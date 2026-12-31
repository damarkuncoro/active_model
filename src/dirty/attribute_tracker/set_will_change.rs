use super::AttributeTracker;

impl<T> AttributeTracker<T> {
    pub fn set_will_change(&mut self) {
        self.is_changed = true;
    }
}
