#[derive(Debug, Clone, PartialEq, Eq)]
pub struct AttributeTracker<T> {
    current: T,
    original: T,
    is_changed: bool,
}

impl<T: Clone + PartialEq> AttributeTracker<T> {
    pub fn new(val: T) -> Self {
        Self {
            current: val.clone(),
            original: val,
            is_changed: false,
        }
    }

    pub fn get(&self) -> &T {
        &self.current
    }

    pub fn original(&self) -> &T {
        &self.original
    }

    pub fn set(&mut self, new_val: T) {
        if self.current != new_val {
            self.current = new_val;
            self.is_changed = self.current != self.original;
        }
    }

    pub fn set_will_change(&mut self) {
        self.is_changed = true;
    }

    pub fn is_changed(&self) -> bool {
        self.is_changed || self.current != self.original
    }

    pub fn change(&self) -> Option<(&T, &T)> {
        if self.is_changed() {
            Some((&self.original, &self.current))
        } else {
            None
        }
    }

    pub fn changes_applied(&mut self) {
        self.original = self.current.clone();
        self.is_changed = false;
    }

    pub fn restore(&mut self) {
        self.current = self.original.clone();
        self.is_changed = false;
    }
}

pub trait Dirty {
    fn is_changed(&self) -> bool;
    fn changed_attributes(&self) -> Vec<String>;
    fn was_changed(&self, attribute: &str) -> bool;
    fn changes_applied(&mut self);
    fn clear_changes_information(&mut self);
    fn restore_attributes(&mut self);
}
