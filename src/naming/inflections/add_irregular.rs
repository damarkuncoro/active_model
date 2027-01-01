use super::Inflections;

impl Inflections {
    /// Registers a reusable singular-to-plural override.
    pub fn irregular(&mut self, singular: impl Into<String>, plural: impl Into<String>) {
        let singular = singular.into();
        let plural = plural.into();
        self.irregular.retain(|(existing, _)| existing != &singular);
        self.irregular.push((singular, plural));
    }
}
