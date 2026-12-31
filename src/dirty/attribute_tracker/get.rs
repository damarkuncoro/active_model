use super::AttributeTracker;

impl<T> AttributeTracker<T> {
    pub fn get(&self) -> &T {
        &self.current
    }
}
