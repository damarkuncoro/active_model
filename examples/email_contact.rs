use active_model_rs::{
    ActiveModelApi, AttributeError, AttributeKind, AttributeSet, Errors, Validate,
};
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
    fn new(
        name: impl Into<String>,
        email: impl Into<String>,
        message: impl Into<String>,
    ) -> Result<Self, AttributeError> {
        let mut contact = Self::default();
        contact.set_name(name.into())?;
        contact.set_email(email.into())?;
        contact.set_message(message.into())?;
        Ok(contact)
    }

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
    let mut email_contact = EmailContact::new("David", "david@example.com", "Hello World")?;
    email_contact.set_name("David".to_owned())?;
    assert!(email_contact.is_valid());
    assert_eq!(email_contact.name().as_deref(), Some("David"));
    println!("Name: {}", email_contact.name().unwrap_or_default());
    println!(
        "{}",
        email_contact.deliver().expect("valid contact can deliver")
    );

    let empty = EmailContact::from_attributes(None)?;
    let errors = empty.deliver().expect_err("empty contact cannot deliver");
    assert_eq!(errors.len(), 3);
    println!("Blocked delivery with {} validation errors", errors.len());
    Ok(())
}
