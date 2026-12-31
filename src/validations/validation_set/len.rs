use super::ValidationSet;

impl<T> ValidationSet<T> {
    pub fn len(&self) -> usize {
        self.rules.len()
    }
}
