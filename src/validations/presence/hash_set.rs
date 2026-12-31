use super::IsPresent;
use std::collections::HashSet;

impl<T, S> IsPresent for HashSet<T, S> {
    fn is_present(&self) -> bool {
        !self.is_empty()
    }
}
