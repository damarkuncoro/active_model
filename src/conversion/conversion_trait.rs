use crate::naming::{ActiveModelName, ModelName};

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

    fn to_partial_path(&self) -> String
    where
        Self: ActiveModelName,
    {
        self.to_partial_path_for(&<Self as ActiveModelName>::model_name())
    }

    /// Builds a partial path from an explicitly supplied model name.
    fn to_partial_path_for(&self, model_name: &ModelName) -> String {
        format!("{}/{}", model_name.collection, model_name.element)
    }
}
