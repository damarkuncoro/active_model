use crate::attributes::AttributeAccess;
use serde_json::{Map, Value};

pub trait SliceAttributes: AttributeAccess {
    /// Returns existing named attributes as an owned map.
    fn slice_attributes(&self, names: &[&str]) -> Map<String, Value> {
        names
            .iter()
            .filter_map(|name| {
                self.read_attribute(name)
                    .cloned()
                    .map(|value| ((*name).to_owned(), value))
            })
            .collect()
    }
}

impl<T: AttributeAccess> SliceAttributes for T {}
