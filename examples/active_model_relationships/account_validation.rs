use active_model_rs::prelude::{validate_presence, Errors, Validate};

impl Validate for super::super::Account {
    fn validate(&self, errors: &mut Errors) {
        validate_presence("name", &self.name, errors, None);
        errors.import("address", &self.address.errors());
    }
}
