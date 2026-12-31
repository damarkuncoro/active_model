use super::ValidationSet;
use crate::errors::Errors;
use crate::validations::validation_each;

impl<T> ValidationSet<T> {
    /// Adds a callback once for each listed attribute (`validates_each` style).
    pub fn add_each<I, S, F>(&mut self, attributes: I, validator: F) -> &mut Self
    where
        I: IntoIterator<Item = S>,
        S: Into<String>,
        F: Fn(&T, &str, &mut Errors) + Send + Sync + 'static,
    {
        self.rules.extend(validation_each(attributes, validator));
        self
    }
}
