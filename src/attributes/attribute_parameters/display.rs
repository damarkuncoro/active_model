use super::AttributeAssignmentError;
use std::fmt;

impl fmt::Display for AttributeAssignmentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ForbiddenAttributes => formatter.write_str("unpermitted attributes"),
            Self::InvalidAttribute(error) => write!(formatter, "{error}"),
        }
    }
}
