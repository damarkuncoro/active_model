#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeTracker<T> {
    current: T,
    original: T,
    is_changed: bool,
}

mod change;
mod changes_applied;
mod get;
mod get_mut;
mod is_changed;
mod new;
mod original;
mod restore;
mod set;
mod set_will_change;
