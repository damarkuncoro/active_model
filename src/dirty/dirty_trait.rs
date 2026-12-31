pub trait Dirty {
    fn is_changed(&self) -> bool;
    fn changed_attributes(&self) -> Vec<String>;
    fn was_changed(&self, attribute: &str) -> bool;
    fn changes_applied(&mut self);
    fn clear_changes_information(&mut self);
    fn restore_attributes(&mut self);
}
