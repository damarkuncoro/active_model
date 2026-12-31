use active_model_rs::{AttributeAccess, AttributeKind, AttributeSet};

struct Person {
    attributes: AttributeSet,
}

impl Default for Person {
    fn default() -> Self {
        let mut attributes = AttributeSet::new();
        attributes
            .register("name", AttributeKind::String, None)
            .expect("schema is valid");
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

active_model_rs::declare_attribute_aliases!(Person, {
    full_name: String => full_name, set_full_name = name, set_name;
});

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut person = Person::default();
    person.set_full_name("Ayu Pratama".into())?;
    assert_eq!(person.name().as_deref(), Some("Ayu Pratama"));
    assert_eq!(person.full_name().as_deref(), Some("Ayu Pratama"));
    println!("Alias reads: {}", person.full_name().unwrap());
    Ok(())
}
