use super::AcceptanceValue;

pub(super) fn default_accepted_values() -> [AcceptanceValue; 2] {
    [
        AcceptanceValue::Bool(true),
        AcceptanceValue::String(String::from("1")),
    ]
}
