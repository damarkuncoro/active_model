use crate::naming::model_name::ModelName;

pub trait ActiveModelName {
    fn model_name() -> ModelName;
}
