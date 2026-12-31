use super::{DynamicComparisonOptions, Target};
use std::sync::Arc;

impl<T, N> DynamicComparisonOptions<T, N> {
    pub fn equal_to<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.equal_to = Some(Arc::new(target) as Target<T, N>);
        self
    }
}
