use active_model_rs::{validate_presence, AttributeKind, AttributeSet, Errors};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut errors = Errors::new();
    let name = "";
    validate_presence("name", &name, &mut errors, None);
    println!("Validation messages: {:?}", errors.full_messages());

    let mut attributes = AttributeSet::new();
    attributes.register("age", AttributeKind::Integer, Some(json!(18)))?;
    attributes.assign("age", json!(21))?;
    println!("Typed attributes: {:?}", attributes.inner());
    Ok(())
}
