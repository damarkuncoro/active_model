use crate::attributes::AttributeAccess;
use serde_json::Value;
use std::collections::HashMap;

/// Per-attribute dirty methods for any model backed by `AttributeSet`.
pub trait AttributeDirty: AttributeAccess {
    fn attribute_change(&self, attribute: &str) -> Option<(Value, Value)> {
        self.attribute_set().attribute_change(attribute)
    }

    fn attribute_changed(&self, attribute: &str, from: Option<&Value>, to: Option<&Value>) -> bool {
        self.attribute_set().attribute_changed(attribute, from, to)
    }

    fn attribute_was(&self, attribute: &str) -> Option<&Value> {
        self.attribute_set().attribute_was(attribute)
    }

    fn attribute_previously_changed(
        &self,
        attribute: &str,
        from: Option<&Value>,
        to: Option<&Value>,
    ) -> bool {
        self.attribute_set()
            .attribute_previously_changed(attribute, from, to)
    }

    fn attribute_previous_change(&self, attribute: &str) -> Option<&(Value, Value)> {
        self.attribute_set().attribute_previous_change(attribute)
    }

    fn attribute_previously_was(&self, attribute: &str) -> Option<&Value> {
        self.attribute_set().attribute_previously_was(attribute)
    }

    fn previous_changes(&self) -> &HashMap<String, (Value, Value)> {
        self.attribute_set().previous_changes()
    }

    fn clear_attribute_change(&mut self, attribute: &str) {
        self.attribute_set_mut().clear_attribute_change(attribute);
    }
}

impl<T: AttributeAccess> AttributeDirty for T {}
