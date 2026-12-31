//! Serde-backed model serialization helpers.

mod active_model_serializer_trait;

pub use active_model_serializer_trait::{
    ActiveModelSerializer, ExtendedSerializationOptions, SerializationOptions,
};
