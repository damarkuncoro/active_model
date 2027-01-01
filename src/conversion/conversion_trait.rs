use crate::naming::ModelName;

pub trait Conversion {
    /// Returns the object itself as its model representation.
    fn to_model(&self) -> &Self {
        self
    }

    fn to_param(&self) -> Option<String> {
        self.is_persisted()
            .then(|| self.to_key())
            .flatten()
            .filter(|key| !key.is_empty())
            .map(|key| key.join(self.param_delimiter()))
    }

    /// Reports whether a key is eligible for URL parameters. Defaults to false.
    fn is_persisted(&self) -> bool {
        false
    }

    /// Delimiter used between key parts in `to_param`; defaults to `-`.
    fn param_delimiter(&self) -> &str {
        "-"
    }

    fn to_key(&self) -> Option<Vec<String>>;

    fn to_partial_path(&self, model_name: &ModelName) -> String {
        format!("{}/{}", model_name.collection, model_name.element)
    }
}
