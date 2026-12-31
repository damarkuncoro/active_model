use super::ValidationSet;

impl<T> ValidationSet<T> {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }
}
