use super::AttributeTracker;

impl<T: Clone + PartialEq> AttributeTracker<T> {
    pub fn set(&mut self, new_val: T) {
        if self.current != new_val {
            self.current = new_val;
            self.is_changed = self.current != self.original;
        }
    }
}
