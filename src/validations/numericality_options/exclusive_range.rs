use super::DynamicNumericalityOptions;
use std::sync::Arc;

impl<T, N> DynamicNumericalityOptions<T, N> {
    pub fn exclusive_range<F: Fn(&T) -> (N, N) + Send + Sync + 'static>(
        mut self,
        target: F,
    ) -> Self {
        self.exclusive_range = Some(Arc::new(target));
        self
    }
}
