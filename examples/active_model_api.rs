use active_model_rs::{
    ActiveModelApi, AttributeAccess, AttributeKind, AttributeSet, SliceAttributes, ValuesAt,
};
use serde_json::{json, Map, Value};

struct Person {
    attributes: AttributeSet,
}

impl Default for Person {
    fn default() -> Self {
        let mut attributes = AttributeSet::new();
        attributes
            .register("name", AttributeKind::String, None)
            .expect("static schema is valid");
        attributes
            .register("age", AttributeKind::Integer, None)
            .expect("static schema is valid");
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

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let attributes = Map::<String, Value>::from_iter([
        ("name".to_owned(), json!("Ayu")),
        ("age".to_owned(), json!(28)),
    ]);
    let person = Person::from_attributes(Some(&attributes))?;
    println!("Selected fields: {:?}", person.slice_attributes(&["name"]));
    println!(
        "Values in order: {:?}",
        person
            .values_at(&["age", "name"])
            .into_iter()
            .map(|value| value.cloned())
            .collect::<Vec<_>>()
    );
    Ok(())
}
