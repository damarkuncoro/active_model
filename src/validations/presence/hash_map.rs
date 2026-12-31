use super::IsPresent;
use std::collections::HashMap;

impl<K, V, S> IsPresent for HashMap<K, V, S> {
    fn is_present(&self) -> bool {
        !self.is_empty()
    }
}
