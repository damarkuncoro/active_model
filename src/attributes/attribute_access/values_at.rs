use crate::attributes::AttributeAccess;
use serde_json::Value;

pub trait ValuesAt: AttributeAccess {
    /// Returns values in the requested order, preserving missing keys as `None`.
    fn values_at<'a>(&'a self, names: &[&str]) -> Vec<Option<&'a Value>> {
        names.iter().map(|name| self.read_attribute(name)).collect()
    }
}

impl<T: AttributeAccess> ValuesAt for T {}
