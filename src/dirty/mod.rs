//! Attribute and model change tracking.

mod attribute_dirty;
mod attribute_tracker;
mod dirty_trait;

pub use attribute_dirty::AttributeDirty;
pub use attribute_tracker::AttributeTracker;
pub use dirty_trait::Dirty;
