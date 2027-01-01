//! A typed collection of foreign keys pointing to child models.

mod add_key;
mod keys;
mod missing_keys;
mod new;
mod remove_key;
mod remove_with_inverse;
mod resolve;
mod sync_inverse;

use std::marker::PhantomData;

/// Holds distinct keys for zero or more models of type `T`.
#[derive(serde::Serialize, serde::Deserialize)]
#[serde(bound(
    serialize = "K: serde::Serialize",
    deserialize = "K: serde::Deserialize<'de>"
))]
pub struct HasMany<T, K> {
    #[serde(rename = "foreign_keys")]
    pub(super) keys: Vec<K>,
    #[serde(skip)]
    pub(super) target: PhantomData<fn() -> T>,
}

impl<T, K> Default for HasMany<T, K> {
    fn default() -> Self {
        Self {
            keys: Vec::new(),
            target: PhantomData,
        }
    }
}
