use super::ValidationRule;
use crate::validations::ValidationCatalog;
use std::sync::Arc;

impl<T> ValidationRule<T> {
    /// Uses a locale catalog as a fallback when a validator supplies an error kind.
    pub fn with_catalog(mut self, locale: impl Into<String>, catalog: ValidationCatalog) -> Self {
        self.catalog = Some((locale.into(), Arc::new(catalog)));
        self
    }
}
