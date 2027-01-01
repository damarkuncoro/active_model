use active_model_rs::{
    ActiveModelApi, ActiveModelBuilder, AttributeAssignmentError, AttributeError, AttributeKind,
    AttributeParameters, Errors, ModelBuildError, ModelFactory, Validate,
};
use serde_json::{json, Map};
active_model_rs::declare_active_model! {
    struct EmailContact {
        builder: EmailContactBuilder,
        attributes: {
            name: String => name, set_name, AttributeKind::String, None;
            email: String => email, set_email, AttributeKind::String, None;
            message: String => message, set_message, AttributeKind::String, None;
        },
        validations: {
            presence: ["name", "email", "message"]
        }
    }
}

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
        (String::from("email"), json!("david@example.com")),
    ]);
    let parameters = AttributeParameters::unpermitted(attributes.clone()).permit(["name", "email"]);
    let email_contact = EmailContact::builder()
        .name("David")
        .email("david@example.com")
        .message("Hello World")
        .build_validated()?;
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

    let error = match ActiveModelBuilder::<EmailContact>::new().build_validated() {
        Ok(_) => panic!("empty contact should fail validation"),
        Err(error) => error,
    };
    assert!(matches!(error, ModelBuildError::Validation(_)));

    let unpermitted = AttributeParameters::unpermitted(attributes.clone());
    assert!(matches!(
        ActiveModelBuilder::<EmailContact>::default().assign_parameters(&unpermitted),
        Err(AttributeAssignmentError::ForbiddenAttributes)
    ));
    assert!(matches!(
        ModelFactory::<EmailContact>::default().assign_parameters(&unpermitted),
        Err(AttributeAssignmentError::ForbiddenAttributes)
    ));

    let unknown_attribute = ActiveModelBuilder::<EmailContact>::default()
        .set_attribute("emial", "david@example.com")
        .build();
    assert!(matches!(
        unknown_attribute,
        Err(AttributeError::UnregisteredAttribute { .. })
            | Err(AttributeError::UnknownAttribute { .. })
    ));
    let invalid_cast = ActiveModelBuilder::<EmailContact>::default()
        .set_attribute("email", json!({ "invalid": "value" }))
        .build();
    assert!(matches!(
        invalid_cast,
        Err(AttributeError::InvalidValue { .. })
    ));

    let factory = ModelFactory::<EmailContact>::new()
        .assign_parameters(&parameters)?
        .set_attribute("message", "Hello World");
    let second_contact = factory.build_validated()?;
    let overrides = Map::from_iter([(String::from("email"), json!("other@example.com"))]);
    let overridden_contact = factory
        .builder()
        .assign_attributes(&overrides)
        .build_validated_with_context(Some("create"))?;
    assert_eq!(second_contact.email().as_deref(), Some("david@example.com"));
    assert_eq!(
        overridden_contact.email().as_deref(),
        Some("other@example.com")
    );
    Ok(())
}
