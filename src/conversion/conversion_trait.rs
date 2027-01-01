use crate::naming::ModelName;

pub trait Conversion {
    /// Returns the object itself as its model representation.
    fn to_model(&self) -> &Self {
        self
    }

    fn to_param(&self) -> Option<String> {
        self.to_key()
            .filter(|key| !key.is_empty())
            .map(|key| key.join("-"))
    }

    fn to_key(&self) -> Option<Vec<String>>;

    fn to_partial_path(&self, model_name: &ModelName) -> String {
        format!("{}/{}", model_name.collection, model_name.element)
    }
}
