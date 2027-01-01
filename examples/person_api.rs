use active_model_rs::{
    ActiveModelApi, ActiveModelBuilder, AttributeAccess, AttributeKind, AttributeSet, Validate,
};
use serde_json::{json, Map, Value};

struct Person {
    attributes: AttributeSet,
}

impl Default for Person {
    fn default() -> Self {
        let mut attributes = AttributeSet::new();
        for name in ["name", "age"] {
            attributes
                .register(name, AttributeKind::String, None)
                .expect("person schema is valid");
        }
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
    age: String => age, set_age;
});

active_model_rs::declare_model_validations!(Person, { presence: ["name"] });

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let attributes = Map::<String, Value>::from_iter([
        ("name".to_owned(), json!("bob")),
        ("age".to_owned(), json!("18")),
    ]);
    let person = Person::from_attributes(Some(&attributes))?;

    assert_eq!(person.name().as_deref(), Some("bob"));
    assert_eq!(person.age().as_deref(), Some("18"));
    assert!(person.is_valid());

    let readable_person = ActiveModelBuilder::<Person>::new()
        .set_attribute("name", "bob")
        .set_attribute("age", "18")
        .build_validated()?;
    assert_eq!(readable_person.name().as_deref(), Some("bob"));
    assert_eq!(readable_person.age().as_deref(), Some("18"));

    let empty_person = Person::from_attributes(None)?;
    assert!(!empty_person.is_valid());
    assert_eq!(
        empty_person.errors().messages_for("name"),
        vec!["can't be blank"]
    );

    println!("name: {}", person.name().unwrap_or_default());
    println!("age: {}", person.age().unwrap_or_default());
    println!("valid: {}", person.is_valid());
    Ok(())
}
