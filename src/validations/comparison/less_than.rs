use super::{DynamicComparisonOptions, Target};
use std::sync::Arc;

impl<T, N> DynamicComparisonOptions<T, N> {
    pub fn less_than<F: Fn(&T) -> N + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.less_than = Some(Arc::new(target) as Target<T, N>);
        self
    }
}
