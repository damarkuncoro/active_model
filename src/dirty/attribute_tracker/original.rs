use super::AttributeTracker;

impl<T> AttributeTracker<T> {
    pub fn original(&self) -> &T {
        &self.original
    }
}
