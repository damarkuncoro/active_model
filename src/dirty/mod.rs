//! Attribute and model change tracking.

mod attribute_tracker;
mod dirty_trait;

pub use attribute_tracker::AttributeTracker;
pub use dirty_trait::Dirty;
