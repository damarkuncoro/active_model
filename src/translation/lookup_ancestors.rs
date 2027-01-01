use super::Translation;
use crate::naming::{ActiveModelName, ModelName};

impl Translation {
    pub fn lookup_ancestors<T: ActiveModelName>() -> Vec<ModelName> {
        vec![T::model_name()]
    }
}
