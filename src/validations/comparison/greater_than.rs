use super::{DynamicComparisonOptions, Target};
use std::sync::Arc;

impl<T, N> DynamicComparisonOptions<T, N> {
    pub fn greater_than<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.greater_than = Some(Arc::new(target) as Target<T, N>);
        self
    }
}
