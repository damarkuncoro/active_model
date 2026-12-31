use super::HasLength;

impl<T: HasLength> HasLength for Option<T> {
    fn length(&self) -> usize {
        match self {
            Some(v) => v.length(),
            None => 0,
        }
    }
    fn is_nil(&self) -> bool {
        self.is_none()
    }
    fn is_blank(&self) -> bool {
        self.as_ref().is_none_or(HasLength::is_blank)
    }
}
