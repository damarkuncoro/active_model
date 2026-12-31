use super::AttributeTracker;

impl<T: PartialEq> AttributeTracker<T> {
    pub fn change(&self) -> Option<(&T, &T)> {
        if self.is_changed() {
            Some((&self.original, &self.current))
        } else {
            None
        }
    }
}
