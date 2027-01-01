use active_model_rs::prelude::{validate_presence, Errors, Validate};

impl Validate for super::super::Address {
    fn validate(&self, errors: &mut Errors) {
        validate_presence("city", &self.city, errors, None);
        validate_presence("country", &self.country, errors, None);
    }
}
