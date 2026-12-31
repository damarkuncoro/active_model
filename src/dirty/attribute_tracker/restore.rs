use super::AttributeTracker;

impl<T: Clone> AttributeTracker<T> {
    pub fn restore(&mut self) {
        self.current = self.original.clone();
        self.is_changed = false;
    }
}
