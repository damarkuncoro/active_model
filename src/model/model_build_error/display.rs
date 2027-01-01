use super::ModelBuildError;
use std::fmt;

impl fmt::Display for ModelBuildError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Attribute(error) => {
                write!(formatter, "model attribute assignment failed: {error}")
            }
            Self::Validation(errors) => write!(
                formatter,
                "model validation failed: {}",
                errors.full_messages().join(", ")
            ),
        }
    }
}
