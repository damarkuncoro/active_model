use super::ValidationSet;

impl<T> ValidationSet<T> {
    /// Returns sorted, unique attribute names with at least one registered rule.
    pub fn attributes(&self) -> Vec<String> {
        let mut attributes = self
            .rules
            .iter()
            .map(|rule| rule.attribute().to_owned())
            .collect::<Vec<_>>();
        attributes.sort();
        attributes.dedup();
        attributes
    }
}
