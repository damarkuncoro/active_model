use active_model_rs::{AttributeAccess, AttributeSet};

struct Contact {
    attributes: AttributeSet,
}

active_model_rs::declare_model_attributes!(Contact, {
    email: String => email, set_email, active_model_rs::AttributeKind::String, None;
    age: i64 => age, set_age, active_model_rs::AttributeKind::Integer, None;
});

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut contact = Contact::default();
    contact.set_email("ayu@example.test".into())?;
    contact.set_age(28)?;
    assert_eq!(contact.email().as_deref(), Some("ayu@example.test"));
    assert_eq!(contact.age(), Some(28));
    assert_eq!(contact.attribute_names(), vec!["age", "email"]);
    println!("{} is {}", contact.email().unwrap(), contact.age().unwrap());
    Ok(())
}
