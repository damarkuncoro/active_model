use active_model_rs::prelude::{Errors, Validate};

impl Validate for super::super::Directory {
    fn validate(&self, errors: &mut Errors) {
        for (index, account) in self.accounts.iter().enumerate() {
            errors.import(format!("accounts.{index}"), &account.errors());
        }
    }
}
