use super::HasLength;

impl HasLength for &str {
    fn length(&self) -> usize {
        self.chars().count()
    }
    fn is_blank(&self) -> bool {
        self.trim().is_empty()
    }
}
