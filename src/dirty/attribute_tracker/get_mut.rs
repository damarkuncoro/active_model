use super::AttributeTracker;

impl<T> AttributeTracker<T> {
    /// Marks the value as changed and returns mutable access to its current value.
    pub fn get_mut(&mut self) -> &mut T {
        self.set_will_change();
        &mut self.current
    }
}
