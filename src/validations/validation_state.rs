use super::Validate;

/// Rails-style inverse validity helpers for model types.
pub trait ValidationState: Validate {
    fn is_invalid(&self) -> bool {
        !self.is_valid()
    }

    fn is_invalid_with_context(&self, context: Option<&str>) -> bool {
        !self.is_valid_with_context(context)
    }
}

impl<T: Validate> ValidationState for T {}
