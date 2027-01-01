//! Typed in-memory association keys and explicit lookup indexes.

mod association_index;
mod belongs_to;
mod has_many;

pub use association_index::AssociationIndex;
pub use belongs_to::BelongsTo;
pub use has_many::HasMany;

/// A single child key owned by a parent; structurally the same as `BelongsTo`.
pub type HasOne<T, K> = BelongsTo<T, K>;
