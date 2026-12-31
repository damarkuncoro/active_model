use super::AttributeSet;
use std::fmt;

impl fmt::Debug for AttributeSet {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AttributeSet")
            .field("attributes", &self.attributes)
            .field("original_attributes", &self.original_attributes)
            .field("typed_attributes", &self.typed_attributes)
            .field("origins", &self.origins)
            .field("definitions", &self.definitions)
            .field("normalizers", &self.normalizers)
            .field("type_registry", &self.type_registry)
            .finish()
    }
}
