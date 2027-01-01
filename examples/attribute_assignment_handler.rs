use active_model_rs::{
    assign_attributes_with_handler, AttributeAccess, AttributeError, AttributeKind, AttributeSet,
};
use serde_json::{json, Map, Value};
use std::collections::HashMap;

#[derive(Default)]
struct Contact {
    attributes: AttributeSet,
    extras: HashMap<String, Value>,
}

impl AttributeAccess for Contact {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut contact = Contact::default();
    contact
        .attributes
        .register("name", AttributeKind::String, None)?;
    let values = Map::from_iter([
        ("name".to_owned(), json!("Ada")),
        ("nickname".to_owned(), json!("Countess")),
    ]);

    assign_attributes_with_handler(&mut contact, &values, |model, name, value| {
        if name == "nickname" {
            model.extras.insert(name.to_owned(), value);
            Ok(())
        } else {
            Err(AttributeError::UnknownAttribute {
                attribute: name.to_owned(),
            })
        }
    })?;

    assert_eq!(contact.attributes.get("name"), Some(&json!("Ada")));
    assert_eq!(contact.extras.get("nickname"), Some(&json!("Countess")));
    println!("Contact attributes assigned, including custom nickname handler.");
    Ok(())
}
