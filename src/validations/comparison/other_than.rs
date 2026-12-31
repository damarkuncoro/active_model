use super::{DynamicComparisonOptions, Target};
use std::sync::Arc;

impl<T, N> DynamicComparisonOptions<T, N> {
    pub fn other_than<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.other_than = Some(Arc::new(target) as Target<T, N>);
        self
    }
}
