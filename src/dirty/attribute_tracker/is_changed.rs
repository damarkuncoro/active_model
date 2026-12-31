use super::AttributeTracker;

impl<T: PartialEq> AttributeTracker<T> {
    pub fn is_changed(&self) -> bool {
        self.is_changed || self.current != self.original
    }
}
