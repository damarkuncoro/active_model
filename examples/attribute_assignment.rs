use active_model_rs::{AttributeAccess, AttributeKind, AttributeSet};
use serde_json::{json, Map, Value};

struct Cat {
    attributes: AttributeSet,
}

active_model_rs::declare_model_attributes!(Cat, {
    name: String => name, set_name, AttributeKind::String, None;
    status: String => status, set_status, AttributeKind::String, None;
});

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut cat = Cat::default();
    let initial = Map::<String, Value>::from_iter([
        (String::from("name"), json!("Gorby")),
        (String::from("status"), json!("yawning")),
    ]);
    cat.assign_attributes(&initial)?;
    assert_eq!(cat.name().as_deref(), Some("Gorby"));
    assert_eq!(cat.status().as_deref(), Some("yawning"));

    let update = Map::<String, Value>::from_iter([(String::from("status"), json!("sleeping"))]);
    cat.assign_attributes(&update)?;
    assert_eq!(cat.name().as_deref(), Some("Gorby"));
    assert_eq!(cat.status().as_deref(), Some("sleeping"));
    println!("{} is {}", cat.name().unwrap(), cat.status().unwrap());
    Ok(())
}
