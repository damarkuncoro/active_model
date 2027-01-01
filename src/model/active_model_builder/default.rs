use super::ActiveModelBuilder;

impl<M> Default for ActiveModelBuilder<M> {
    fn default() -> Self {
        Self::new()
    }
}
