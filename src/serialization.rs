use serde::Serialize;
use serde_json::Value;

pub trait ActiveModelSerializer: Serialize {
    fn as_json(&self) -> Result<Value, serde_json::Error> {
        serde_json::to_value(self)
    }

    fn to_json_string(&self) -> Result<String, serde_json::Error> {
        serde_json::to_string(self)
    }
}

impl<T: Serialize> ActiveModelSerializer for T {}
