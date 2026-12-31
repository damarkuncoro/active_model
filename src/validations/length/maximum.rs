use super::DynamicLengthOptions;
use std::sync::Arc;

impl<M> DynamicLengthOptions<M> {
    pub fn maximum<F: Fn(&M) -> usize + Send + Sync + 'static>(mut self, target: F) -> Self {
        self.maximum = Some(Arc::new(target));
        self
    }
}
