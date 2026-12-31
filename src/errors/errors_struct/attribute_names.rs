use super::Errors;

impl Errors {
    /// Returns sorted, unique attribute names that currently have errors.
    pub fn attribute_names(&self) -> Vec<String> {
        let mut attributes = self
            .errors
            .iter()
            .map(|error| error.attribute.clone())
            .collect::<Vec<_>>();
        attributes.sort();
        attributes.dedup();
        attributes
    }
}
