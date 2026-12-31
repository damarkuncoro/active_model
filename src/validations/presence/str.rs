use super::IsPresent;

impl IsPresent for &str {
    fn is_present(&self) -> bool {
        !self.trim().is_empty()
    }
}
