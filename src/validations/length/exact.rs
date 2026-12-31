use super::DynamicLengthOptions;
use std::sync::Arc;

impl<M> DynamicLengthOptions<M> {
    pub fn exact<F: Fn(&M) -> usize + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.exact = Some(Arc::new(target));
        self
    }
}
