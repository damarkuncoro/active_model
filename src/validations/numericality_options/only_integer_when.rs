use super::DynamicNumericalityOptions;
use std::sync::Arc;

impl<T, N> DynamicNumericalityOptions<T, N> {
    pub fn only_integer_when<F: Fn(&T) -> bool + Send + Sync + 'static>(
        mut self,
        condition: F,
    ) -> Self {
        self.dynamic_only_integer = Some(Arc::new(condition));
        self
    }
}
