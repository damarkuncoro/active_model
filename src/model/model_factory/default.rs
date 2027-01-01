use super::ModelFactory;

impl<M> Default for ModelFactory<M> {
    fn default() -> Self {
        Self::new()
    }
}
