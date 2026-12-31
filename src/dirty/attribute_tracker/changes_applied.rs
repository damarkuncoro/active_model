use super::AttributeTracker;

impl<T: Clone> AttributeTracker<T> {
    pub fn changes_applied(&mut self) {
        self.original = self.current.clone();
        self.is_changed = false;
    }
}
