use super::ModelFactory;
use crate::model::ActiveModelBuilder;

impl<M> ModelFactory<M> {
    /// Creates a fresh builder seeded with this factory's reusable attributes.
    pub fn builder(&self) -> ActiveModelBuilder<M> {
        ActiveModelBuilder::<M>::new().assign_attributes(&self.attributes)
    }
}
