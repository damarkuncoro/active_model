use active_model_rs::{
    AttributeAccess, AttributeDirty, AttributeKind, AttributeSet, AttributeTracker, Dirty,
};
use serde_json::json;

struct Form {
    attributes: AttributeSet,
}

impl AttributeAccess for Form {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut title = AttributeTracker::new(String::from("Draft"));
    title.set(String::from("Published"));
    println!("Change: {:?}", title.change());
    title.changes_applied();

    let mut tags = AttributeTracker::new(vec![String::from("rust")]);
    tags.get_mut().push(String::from("active-model"));
    assert!(tags.is_changed());
    assert_eq!(
        tags.change(),
        Some((
            &vec![String::from("rust")],
            &vec![String::from("rust"), String::from("active-model")]
        ))
    );

    let mut attributes = AttributeSet::new();
    attributes.register("status", AttributeKind::String, Some(json!("draft")))?;
    attributes.assign("status", json!("published"))?;
    println!("Changed keys: {:?}", attributes.changed_attributes());
    attributes.restore_attributes();
    println!("Restored status: {:?}", attributes.get("status"));

    let mut form = Form { attributes };
    form.write_attribute("status", json!("published"))?;
    assert!(form.attribute_changed("status", Some(&json!("draft")), Some(&json!("published"))));
    assert_eq!(form.attribute_was("status"), Some(&json!("draft")));
    println!("Status change: {:?}", form.attribute_change("status"));
    Ok(())
}
