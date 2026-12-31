use super::IsPresent;

impl IsPresent for bool {
    fn is_present(&self) -> bool {
        *self
    }
}
