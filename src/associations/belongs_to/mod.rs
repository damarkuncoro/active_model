//! A typed foreign key pointing to one target model.

mod foreign_key;
mod is_resolved;
mod new;
mod resolve;
mod set_foreign_key;

use std::marker::PhantomData;

/// Holds an optional foreign key to a model of type `T`.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "K: serde::Serialize",
    deserialize = "K: serde::Deserialize<'de>"
))]
pub struct BelongsTo<T, K> {
    #[serde(rename = "foreign_key")]
    pub(super) foreign_key: Option<K>,
    #[serde(skip)]
    pub(super) target: PhantomData<fn() -> T>,
}

impl<T, K> Default for BelongsTo<T, K> {
    fn default() -> Self {
        Self {
            foreign_key: None,
            target: PhantomData,
        }
    }
}
