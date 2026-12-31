use super::IsPresent;

impl IsPresent for String {
    fn is_present(&self) -> bool {
        !self.trim().is_empty()
    }
}
