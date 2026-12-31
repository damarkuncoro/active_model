use super::DynamicLengthOptions;
use std::sync::Arc;

impl<M> DynamicLengthOptions<M> {
    pub fn within<F: Fn(&M) -> std::ops::RangeInclusive<usize> + Send + Sync + 'static>(
        mut self,
        target: F,
    ) -> Self {
        self.in_range = Some(Arc::new(target));
        self
    }
}
