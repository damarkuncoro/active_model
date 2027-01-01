use super::ModelFactory;
use crate::attributes::AttributeError;
use crate::model::ActiveModelApi;

impl<M: ActiveModelApi> ModelFactory<M> {
    /// Builds a new model using the factory's reusable default attributes.
    pub fn build(&self) -> Result<M, AttributeError> {
        self.builder().build()
    }
}
