use active_model_rs::{ActiveModelApi, AttributeKind, AttributeSet, Errors, Validate};
use serde_json::{json, Map};

struct EmailContact {
    attributes: AttributeSet,
}

active_model_rs::declare_model_attributes!(EmailContact, {
    name: String => name, set_name, AttributeKind::String, None;
    email: String => email, set_email, AttributeKind::String, None;
    message: String => message, set_message, AttributeKind::String, None;
});

active_model_rs::declare_model_validations!(EmailContact, {
    presence: ["name", "email", "message"]
});

impl EmailContact {
    fn deliver(&self) -> Result<String, Errors> {
        let errors = self.errors();
        if errors.is_empty() {
            Ok(format!(
                "Message queued for {}",
                self.email().unwrap_or_default()
            ))
        } else {
            Err(errors)
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let attributes = Map::from_iter([
        (String::from("name"), json!("David")),
        (String::from("email"), json!("david@example.test")),
        (String::from("message"), json!("Hello World")),
    ]);
    let contact = EmailContact::from_attributes(Some(&attributes))?;
    assert!(contact.is_valid());
    println!("{}", contact.deliver().expect("valid contact can deliver"));

    let empty = EmailContact::from_attributes(None)?;
    let errors = empty.deliver().expect_err("empty contact cannot deliver");
    assert_eq!(errors.len(), 3);
    println!("Blocked delivery with {} validation errors", errors.len());
    Ok(())
}
