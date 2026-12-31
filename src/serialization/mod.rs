//! Serde-backed model serialization helpers.

mod active_model_serializer_trait;
mod xml;

pub use active_model_serializer_trait::{
    ActiveModelSerializer, ExtendedSerializationOptions, NestedSerializationOptions,
    SerializationOptions,
};
pub use xml::{ActiveModelXmlSerializer, NestedXmlSerializationOptions, XmlSerializationOptions};
