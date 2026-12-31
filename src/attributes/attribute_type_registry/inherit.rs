use super::AttributeTypeRegistry;

impl AttributeTypeRegistry {
    pub(crate) fn inherit(&mut self, parent: &Self) {
        for (name, cast) in &parent.types {
            self.types
                .entry(name.clone())
                .or_insert_with(|| cast.clone());
        }
    }
}
