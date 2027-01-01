use crate::attributes::{AttributeAccess, AttributeError};
use serde_json::{Map, Value};

/// Assigns declared attributes and delegates unknown keys to a caller handler.
pub fn assign_attributes_with_handler<M, F>(
    model: &mut M,
    values: &Map<String, Value>,
    mut handler: F,
) -> Result<(), AttributeError>
where
    M: AttributeAccess,
    F: FnMut(&mut M, &str, Value) -> Result<(), AttributeError>,
{
    for (name, value) in values {
        match model.write_attribute(name, value.clone()) {
            Ok(()) => {}
            Err(AttributeError::UnknownAttribute { .. })
            | Err(AttributeError::UnregisteredAttribute { .. }) => {
                handler(model, name, value.clone())?;
            }
            Err(error) => return Err(error),
        }
    }
    Ok(())
}
