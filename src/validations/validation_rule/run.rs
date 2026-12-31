use super::humanize_attribute::humanize_attribute;
use super::ValidationRule;
use crate::errors::Errors;
use crate::validations::{StrictValidationError, ValidationValueState};

impl<T> ValidationRule<T> {
    pub(crate) fn run(
        &self,
        model: &T,
        context: Option<&str>,
        errors: &mut Errors,
    ) -> Option<StrictValidationError> {
        if !self.contexts.is_empty()
            && !context
                .is_some_and(|context| self.contexts.iter().any(|required| required == context))
        {
            return None;
        }
        if context.is_some_and(|context| {
            self.except_contexts
                .iter()
                .any(|excluded| excluded == context)
        }) {
            return None;
        }
        if self.conditions.iter().any(|condition| !condition(model)) {
            return None;
        }
        if self
            .unless_conditions
            .iter()
            .any(|condition| condition(model))
        {
            return None;
        }
        if let Some(state) = &self.value_state {
            match state(model) {
                ValidationValueState::Nil if self.options.allow_nil => return None,
                ValidationValueState::Blank if self.options.allow_blank => return None,
                _ => {}
            }
        }
        let start = errors.len();
        (self.validator)(model, errors);
        if errors.len() == start {
            return None;
        }
        let error_kind = &errors.inner()[start].kind;
        let translated_template = self
            .catalog
            .as_ref()
            .and_then(|(locale, catalog)| {
                catalog.message_for(
                    locale,
                    self.model_key.as_deref(),
                    &self.attribute,
                    error_kind,
                )
            });
        if let Some(template) = self.options.message.as_deref().or(translated_template) {
            let translated_attribute = self
                .catalog
                .as_ref()
                .and_then(|(locale, catalog)| catalog.attribute_name(locale, &self.attribute))
                .map(str::to_owned)
                .unwrap_or_else(|| humanize_attribute(&self.attribute));
            let mut message = template
                .replace("%{attribute}", &self.attribute)
                .replace("%{translated_attribute_name}", &translated_attribute)
                .replace("%{attribute_name}", &translated_attribute)
                .replace(
                    "%{value}",
                    &self
                        .value_display
                        .as_ref()
                        .map_or_else(String::new, |display| display(model)),
                )
                .replace("%{count}", self.options.count.as_deref().unwrap_or(""));
            for (name, value) in &self.options.interpolations {
                message = message.replace(&format!("%{{{name}}}"), value);
            }
            errors.replace_messages_since(start, &message);
        }
        if self.options.strict {
            let error = errors.inner()[start].clone();
            Some(StrictValidationError {
                attribute: error.attribute,
                kind: error.kind,
                message: error.message,
            })
        } else {
            None
        }
    }
}
