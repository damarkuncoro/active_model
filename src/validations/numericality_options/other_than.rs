use super::DynamicNumericalityOptions;
use std::sync::Arc;

impl<T, N> DynamicNumericalityOptions<T, N> {
    pub fn other_than<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.other_than = Some(Arc::new(target));
        self
    }
}
