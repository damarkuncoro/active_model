use super::AttributeNormalization;
use std::fmt;

impl fmt::Debug for AttributeNormalization {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("AttributeNormalization")
            .field("apply_to_nil", &self.apply_to_nil)
            .finish_non_exhaustive()
    }
}
