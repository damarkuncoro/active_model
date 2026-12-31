use super::DynamicNumericalityOptions;
use std::sync::Arc;

impl<T, N> DynamicNumericalityOptions<T, N> {
    pub fn in_range<F: Fn(&T) -> (N, N) + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.in_range = Some(Arc::new(target));
        self
    }
}
