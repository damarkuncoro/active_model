use active_model_rs::prelude::{ActiveModelName, ModelName};

impl ActiveModelName for super::super::Account {
    fn model_name() -> ModelName {
        ModelName::new("Account")
    }
}
