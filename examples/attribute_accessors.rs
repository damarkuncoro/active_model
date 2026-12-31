use active_model_rs::{AttributeAccess, AttributeKind, AttributeSet};

struct Contact {
    attributes: AttributeSet,
}

impl Default for Contact {
    fn default() -> Self {
        let mut attributes = AttributeSet::new();
        attributes
            .register("email", AttributeKind::String, None)
            .expect("schema is valid");
        attributes
            .register("age", AttributeKind::Integer, None)
            .expect("schema is valid");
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

active_model_rs::declare_attribute_accessors!(Contact, {
    email: String => email, set_email;
    age: i64 => age, set_age;
});

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut contact = Contact::default();
    contact.set_email("ayu@example.test".into())?;
    contact.set_age(28)?;
    assert_eq!(contact.email().as_deref(), Some("ayu@example.test"));
    assert_eq!(contact.age(), Some(28));
    println!("{} is {}", contact.email().unwrap(), contact.age().unwrap());
    Ok(())
}
