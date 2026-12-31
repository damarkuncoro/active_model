use super::IsPresent;

impl<T> IsPresent for &[T] {
    fn is_present(&self) -> bool {
        !self.is_empty()
    }
}
