use active_model_rs::{AttributeKind, AttributeSet, AttributeTracker, Dirty};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut title = AttributeTracker::new(String::from("Draft"));
    title.set(String::from("Published"));
    println!("Change: {:?}", title.change());
    title.changes_applied();

    let mut attributes = AttributeSet::new();
    attributes.register("status", AttributeKind::String, Some(json!("draft")))?;
    attributes.assign("status", json!("published"))?;
    println!("Changed keys: {:?}", attributes.changed_attributes());
    attributes.restore_attributes();
    println!("Restored status: {:?}", attributes.get("status"));
    Ok(())
}
