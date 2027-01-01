use super::ModelBuildError;
use std::error::Error;

impl Error for ModelBuildError {
    fn source(&self) -> Option<&(dyn Error + 'static)> {
        match self {
            Self::Attribute(error) => Some(error),
            Self::Validation(_) => None,
        }
    }
}
