use active_model_rs::{
    declare_attribute_accessors, declare_attribute_methods, AttributeAccess, AttributeKind,
    AttributeSet,
};
use serde_json::json;

#[derive(Default)]
struct Contact {
    attributes: AttributeSet,
}

impl Contact {
    fn new() -> Self {
        let mut attributes = AttributeSet::new();
        attributes
            .register("name", AttributeKind::String, Some(json!("")))
            .expect("name schema is valid");
        Self { attributes }
    }
}

impl AttributeAccess for Contact {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

declare_attribute_accessors!(Contact, {
    name: String => name, set_name;
});

declare_attribute_methods!(Contact, {
    clear { clear_name => "name"; }
    present { name_present => "name"; }
    has { has_name => "name"; }
});

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut contact = Contact::new();
    contact.set_name("Ada".to_owned())?;

    assert!(contact.has_name());
    assert!(contact.name_present());
    contact.clear_name()?;
    assert!(!contact.name_present());
    Ok(())
}
