use super::ActiveModelBuilder;
use crate::attributes::AttributeError;
use crate::model::ActiveModelApi;

impl<M: ActiveModelApi> ActiveModelBuilder<M> {
    /// Builds the configured model after validating and casting its attributes.
    pub fn build(self) -> Result<M, AttributeError> {
        M::from_attributes(Some(&self.attributes))
    }
}
