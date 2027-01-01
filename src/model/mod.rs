//! Active Model behavior assembled from model traits.

mod active_model_api;
mod active_model_builder;
mod active_model_trait;
mod model_build_error;

pub use active_model_api::ActiveModelApi;
pub use active_model_builder::ActiveModelBuilder;
pub use active_model_trait::ActiveModel;
pub use model_build_error::ModelBuildError;
