use active_model_rs::{
    ActiveModelApi, ActiveModelName, AttributeAccess, AttributeKind, AttributeSet, Conversion,
    ModelName, Validate, ValidationCatalog, ValidationRule, ValidationSet,
};
use serde_json::{json, Map, Value};

struct EmailContact {
    attributes: AttributeSet,
}

impl Default for EmailContact {
    fn default() -> Self {
        let mut attributes = AttributeSet::new();
        for name in ["name", "email", "message"] {
            attributes
                .register(name, AttributeKind::String, None)
                .expect("email contact schema is valid");
        }
        Self { attributes }
    }
}

impl AttributeAccess for EmailContact {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

active_model_rs::declare_attribute_accessors!(EmailContact, {
    name: String => name, set_name;
    email: String => email, set_email;
    message: String => message, set_message;
});

impl ActiveModelName for EmailContact {
    fn model_name() -> ModelName {
        ModelName::new("EmailContact")
    }
}

impl Conversion for EmailContact {
    fn to_key(&self) -> Option<Vec<String>> {
        None
    }
}

impl Validate for EmailContact {
    fn validate(&self, errors: &mut active_model_rs::Errors) {
        let mut catalog = ValidationCatalog::with_builtin_messages();
        catalog.insert_model_message("en", "email_contact", "blank", "must be provided");
        catalog.insert_attribute_message("en", "email_contact", "email", "blank", "is required");
        let mut rules = ValidationSet::new();
        for attribute in ["name", "email", "message"] {
            rules.add(
                ValidationRule::with_registered_attribute(
                    attribute,
                    move |contact: &EmailContact, errors| {
                        let value = contact.read_attribute(attribute).unwrap_or(&Value::Null);
                        active_model_rs::validate_presence(attribute, value, errors, None);
                    },
                )
                .with_catalog("en", catalog.clone())
                .with_model_key("email_contact"),
            );
        }
        rules.validate(self, None, errors);
    }
}

impl EmailContact {
    fn deliver(&self) -> Result<String, active_model_rs::Errors> {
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
    let attributes = Map::<String, Value>::from_iter([
        ("name".to_owned(), json!("David")),
        ("email".to_owned(), json!("david@example.test")),
        ("message".to_owned(), json!("Hello World")),
    ]);
    let contact = EmailContact::from_attributes(Some(&attributes))?;
    assert_eq!(contact.name().as_deref(), Some("David"));
    assert!(std::ptr::eq(contact.to_model(), &contact));
    assert_eq!(EmailContact::model_name().name, "EmailContact");
    assert!(contact.is_valid());
    println!("Conversion param: {:?}", contact.to_param());
    println!(
        "Delivery: {}",
        contact.deliver().expect("valid contact can be delivered")
    );

    let mut catalog = ValidationCatalog::with_builtin_messages();
    catalog.insert_model_message("en", "email_contact", "blank", "must be provided");
    catalog.insert_attribute_message("en", "email_contact", "email", "blank", "is required");
    catalog.insert_model_attribute_name("en", "email_contact", "email", "Email address");
    catalog.insert_model_name("en", "email_contact", "Email inquiry");
    println!(
        "Human name: {}",
        catalog.human_attribute_name_for_model("en", "email_contact", "email")
    );
    assert_eq!(
        catalog.human_model_name("en", "email_contact", &EmailContact::model_name().human),
        "Email inquiry"
    );

    let empty = EmailContact::from_attributes(None)?;
    assert!(!empty.is_valid());
    let errors = empty
        .deliver()
        .expect_err("empty contact must not be delivered");
    assert_eq!(errors.len(), 3);
    let localized = errors.full_messages_in_model("en", "email_contact", &catalog);
    assert_eq!(localized[1], "Email address is required");
    assert_eq!(localized[0], "Name must be provided");
    println!("Empty contact errors: {localized:?}");
    Ok(())
}
