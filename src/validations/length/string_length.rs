use super::HasLength;

impl HasLength for String {
    fn length(&self) -> usize {
        self.chars().count()
    }
    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }
}
