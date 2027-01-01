use super::ModelFactory;
use crate::attributes::AttributeError;
use crate::model::{ActiveModelApi, ActiveModelBuilder};

impl<M: ActiveModelApi> ModelFactory<M> {
    /// Builds a new model using the factory's reusable default attributes.
    pub fn build(&self) -> Result<M, AttributeError> {
        ActiveModelBuilder::<M>::new()
            .assign_attributes(&self.attributes)
            .build()
    }
}
