use super::DynamicNumericalityOptions;
use std::sync::Arc;

impl<T, N> DynamicNumericalityOptions<T, N> {
    pub fn greater_than_or_equal_to<F: Fn(&T) -> N + Send + Sync + 'static>(
        mut self,
        target: F,
    ) -> Self {
        self.greater_than_or_equal_to = Some(Arc::new(target));
        self
    }
}
