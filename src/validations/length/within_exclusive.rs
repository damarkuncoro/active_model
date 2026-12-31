use super::DynamicLengthOptions;
use std::sync::Arc;

impl<M> DynamicLengthOptions<M> {
    pub fn within_exclusive<F: Fn(&M) -> std::ops::Range<usize> + Send + Sync + 'static>(
        mut self,
        target: F,
    ) -> Self {
        self.exclusive_range = Some(Arc::new(target));
        self
    }
}
