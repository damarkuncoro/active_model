use crate::errors::Errors;
use crate::validations::{validation_each, StrictValidationError, ValidationRule};

/// A reusable collection of model-specific validation rules.
#[derive(Clone, Default)]
pub struct ValidationSet<T> {
    rules: Vec<ValidationRule<T>>,
}

impl<T> ValidationSet<T> {
    pub fn new() -> Self {
        Self { rules: Vec::new() }
    }

    pub fn add(&mut self, rule: ValidationRule<T>) -> &mut Self {
        self.rules.push(rule);
        self
    }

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

    /// Runs context-free rules in every context and `.on` rules only in their context.
    pub fn validate(&self, model: &T, context: Option<&str>, errors: &mut Errors) {
        for rule in &self.rules {
            let _ = rule.run(model, context, errors);
        }
    }

    /// Runs rules and returns immediately when a rule marked strict fails.
    pub fn validate_strict(
        &self,
        model: &T,
        context: Option<&str>,
        errors: &mut Errors,
    ) -> Result<(), StrictValidationError> {
        for rule in &self.rules {
            if let Some(error) = rule.run(model, context, errors) {
                return Err(error);
            }
        }
        Ok(())
    }

    pub fn len(&self) -> usize {
        self.rules.len()
    }

    pub fn is_empty(&self) -> bool {
        self.rules.is_empty()
    }

    /// Returns all rules registered for one attribute, preserving declaration order.
    pub fn rules_for(&self, attribute: &str) -> Vec<&ValidationRule<T>> {
        self.rules
            .iter()
            .filter(|rule| rule.attribute() == attribute)
            .collect()
    }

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

    /// Removes and returns every rule for the named attribute.
    pub fn remove_attribute(&mut self, attribute: &str) -> Vec<ValidationRule<T>> {
        let mut removed = Vec::new();
        let mut kept = Vec::with_capacity(self.rules.len());
        for rule in self.rules.drain(..) {
            if rule.attribute() == attribute {
                removed.push(rule);
            } else {
                kept.push(rule);
            }
        }
        self.rules = kept;
        removed
    }

    /// Removes all rules from the set.
    pub fn clear(&mut self) {
        self.rules.clear();
    }
}
