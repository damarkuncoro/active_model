pub mod confirmation;
pub mod format;
pub mod inclusion;
pub mod length;
pub mod numericality;
pub mod presence;

use crate::errors::Errors;

pub trait Validate {
    fn validate(&self, errors: &mut Errors);

    fn is_valid(&self) -> bool {
        let mut errors = Errors::new();
        self.validate(&mut errors);
        errors.is_empty()
    }

    fn errors(&self) -> Errors {
        let mut errors = Errors::new();
        self.validate(&mut errors);
        errors
    }
}
