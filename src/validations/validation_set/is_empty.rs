use super::ValidationSet;

impl<T> ValidationSet<T> {
    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }
}
