use active_model_rs::prelude::{ActiveModelName, ModelName};

impl ActiveModelName for super::super::Directory {
    fn model_name() -> ModelName {
        ModelName::new("Directory")
    }
}
