use super::DynamicLengthOptions;
use std::sync::Arc;

impl<M> DynamicLengthOptions<M> {
    pub fn minimum<F: Fn(&M) -> usize + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.minimum = Some(Arc::new(target));
        self
    }
}
