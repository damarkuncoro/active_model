use crate::attributes::AttributeError;
use crate::errors::Errors;

pub trait Callbacks {
    fn before_validation(&mut self) {}
    fn normalize_attributes(&mut self) -> Result<(), Vec<AttributeError>> {
        Ok(())
    }
    fn after_validation(&mut self, _errors: &mut Errors) {}
}
