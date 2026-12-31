use super::HasLength;

impl<T> HasLength for Vec<T> {
    fn length(&self) -> usize {
        self.len()
    }
    fn is_blank(&self) -> bool {
        self.is_empty()
    }
}
