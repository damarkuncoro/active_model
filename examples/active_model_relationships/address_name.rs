use active_model_rs::prelude::{ActiveModelName, ModelName};

impl ActiveModelName for super::super::Address {
    fn model_name() -> ModelName {
        ModelName::new("Address")
    }
}
