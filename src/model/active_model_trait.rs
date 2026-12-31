use crate::conversion::Conversion;
use crate::dirty::Dirty;
use crate::errors::Errors;
use crate::naming::ActiveModelName;
use crate::validations::Validate;

pub trait ActiveModel: ActiveModelName + Validate + Dirty + Conversion {
    fn persisted(&self) -> bool {
        self.to_key().map(|k| !k.is_empty()).unwrap_or(false)
    }

    fn is_new_record(&self) -> bool {
        !self.persisted()
    }

    fn validate_and_save(&mut self) -> Result<bool, Errors> {
        let errors = self.errors();
        if errors.is_empty() {
            self.changes_applied();
            Ok(true)
        } else {
            Err(errors)
        }
    }
}
