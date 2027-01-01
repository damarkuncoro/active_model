//! An explicit in-memory key-to-model lookup table.

mod contains_key;
mod get;
mod get_mut;
mod insert;
mod is_empty;
mod len;
mod new;
mod remove;

use std::collections::HashMap;

/// Resolves association keys against records supplied by the application.
pub struct AssociationIndex<K, T> {
    pub(super) records: HashMap<K, T>,
}

impl<K, T> Default for AssociationIndex<K, T> {
    fn default() -> Self {
        Self {
            records: HashMap::new(),
        }
    }
}
