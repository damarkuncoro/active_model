use super::ValidationSet;
use crate::errors::Errors;

impl<T> ValidationSet<T> {
    /// Runs context-free rules in every context and `.on` rules only in their context.
    pub fn validate(&self, model: &T, context: Option<&str>, errors: &mut Errors) {
        for rule in &self.rules {
            let _ = rule.run(model, context, errors);
        }
    }
}
