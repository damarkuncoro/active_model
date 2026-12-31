use crate::attributes::{AttributeAccess, AttributeError};
use serde_json::{Map, Value};
use std::collections::HashSet;
use std::fmt;

/// Named parameters that must be explicitly permitted before mass assignment.
#[derive(Debug, Clone, PartialEq)]
pub struct AttributeParameters {
    values: Map<String, Value>,
    permitted: bool,
}

impl AttributeParameters {
    /// Creates an untrusted parameter set. It cannot be mass-assigned yet.
    pub fn unpermitted(values: Map<String, Value>) -> Self {
        Self {
            values,
            permitted: false,
        }
    }

    /// Permits only the listed keys, discarding all other submitted keys.
    pub fn permit<I, S>(mut self, allowed: I) -> Self
    where
        I: IntoIterator<Item = S>,
        S: AsRef<str>,
    {
        let allowed = allowed
            .into_iter()
            .map(|key| key.as_ref().to_owned())
            .collect::<HashSet<_>>();
        self.values.retain(|key, _| allowed.contains(key));
        self.permitted = true;
        self
    }

    pub fn is_permitted(&self) -> bool {
        self.permitted
    }

    pub fn values(&self) -> &Map<String, Value> {
        &self.values
    }
}

/// Failure raised when unpermitted or invalid parameters are assigned.
#[derive(Debug, Clone, PartialEq)]
pub enum AttributeAssignmentError {
    ForbiddenAttributes,
    InvalidAttribute(AttributeError),
}

impl fmt::Display for AttributeAssignmentError {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::ForbiddenAttributes => formatter.write_str("unpermitted attributes"),
            Self::InvalidAttribute(error) => write!(formatter, "{error}"),
        }
    }
}

impl std::error::Error for AttributeAssignmentError {}

/// Assigns a parameter set only after its keys have been explicitly permitted.
pub fn assign_parameters<T: AttributeAccess>(
    model: &mut T,
    parameters: &AttributeParameters,
) -> Result<(), AttributeAssignmentError> {
    if !parameters.is_permitted() {
        return Err(AttributeAssignmentError::ForbiddenAttributes);
    }
    model
        .assign_attributes(parameters.values())
        .map_err(AttributeAssignmentError::InvalidAttribute)
}
