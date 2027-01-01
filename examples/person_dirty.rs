use active_model_rs::{AttributeAccess, AttributeDirty, AttributeKind, AttributeSet, Dirty};
use serde_json::json;

struct Person {
    attributes: AttributeSet,
}

impl Default for Person {
    fn default() -> Self {
        let mut attributes = AttributeSet::new();
        attributes
            .register("name", AttributeKind::String, None)
            .expect("person schema is valid");
        Self { attributes }
    }
}

impl AttributeAccess for Person {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

active_model_rs::declare_attribute_accessors!(Person, {
    name: String => name, set_name;
});

active_model_rs::delegate_attribute_set_dirty!(Person, attributes);

impl Person {
    fn save(&mut self) {
        self.changes_applied();
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut person = Person::default();
    assert_eq!(person.name(), None);
    assert!(!person.is_changed());

    person.set_name("bob".to_owned())?;
    assert!(person.is_changed());
    assert_eq!(person.changed_attributes(), ["name"]);
    assert_eq!(
        person.attributes.changes().get("name"),
        Some(&(json!(null), json!("bob")))
    );
    person.save();

    person.set_name("robert".to_owned())?;
    person.save();
    assert_eq!(
        person.previous_changes().get("name"),
        Some(&(json!("bob"), json!("robert")))
    );
    println!("previous changes: {:?}", person.previous_changes());
    Ok(())
}
