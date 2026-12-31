use crate::naming::ModelName;

pub trait Conversion {
    fn to_param(&self) -> Option<String> {
        self.to_key().map(|k| k.join("-"))
    }

    fn to_key(&self) -> Option<Vec<String>>;

    fn to_partial_path(&self, model_name: &ModelName) -> String {
        format!("{}/{}", model_name.collection, model_name.element)
    }
}
