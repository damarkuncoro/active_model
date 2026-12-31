use super::AttributeSet;

impl AttributeSet {
    /// Returns sorted names of registered attributes.
    pub fn attribute_names(&self) -> Vec<String> {
        let mut names = self.definitions.keys().cloned().collect::<Vec<_>>();
        names.sort();
        names
    }
}
