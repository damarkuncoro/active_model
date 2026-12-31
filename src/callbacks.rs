use crate::errors::Errors;

pub trait Callbacks {
    fn before_validation(&mut self) {}
    fn after_validation(&mut self, _errors: &mut Errors) {}
}
