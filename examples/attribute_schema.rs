use active_model_rs::{
    AttributeAccess, AttributeKind, AttributeSet, Callbacks, Errors, Validate,
    ValidateWithCallbacks,
};
use serde_json::{json, Value};

struct User {
    attributes: AttributeSet,
}

impl User {
    fn new() -> Result<Self, Box<dyn std::error::Error>> {
        let mut attributes = AttributeSet::new();
        attributes.register("name", AttributeKind::String, Some(json!("")))?;
        attributes.register_with_default("locale", AttributeKind::String, || json!("en"))?;
        attributes.normalize_with("name", false, |value| {
            Value::String(value.as_str().unwrap_or_default().trim().to_owned())
        })?;
        Ok(Self { attributes })
    }
}

impl AttributeAccess for User {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

impl Validate for User {
    fn validate(&self, errors: &mut Errors) {
        if self
            .read_attribute("name")
            .and_then(Value::as_str)
            .unwrap_or_default()
            .is_empty()
        {
            errors.add("name", "blank", "can't be blank");
        }
    }
}

impl Callbacks for User {
    fn normalize_attributes(&mut self) -> Result<(), Vec<active_model_rs::AttributeError>> {
        self.normalize_registered_attributes()
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // A derived schema explicitly inherits the base definition and its normalizer.
    let mut base_schema = AttributeSet::new();
    base_schema.register("name", AttributeKind::String, Some(json!("")))?;
    base_schema.normalize_with("name", false, |value| {
        Value::String(value.as_str().unwrap_or_default().trim().to_owned())
    })?;

    let mut admin_schema = AttributeSet::new();
    admin_schema.inherit_schema(&base_schema)?;
    admin_schema.register("role", AttributeKind::String, Some(json!("admin")))?;
    assert_eq!(admin_schema.attribute_names(), vec!["name", "role"]);
    assert!(admin_schema.validate_schema().is_ok());

    let mut user = User::new()?;
    user.assign_attributes(&serde_json::Map::from_iter([
        (String::from("name"), json!("  Ada Lovelace  ")),
        (String::from("locale"), json!("id")),
    ]))?;
    let errors = user.validate_with_callbacks(None);
    assert!(errors.is_empty());
    assert_eq!(user.read_attribute("name"), Some(&json!("Ada Lovelace")));

    // Direct map writes are detectable as schema violations.
    user.attributes.set("unknown", json!(true));
    assert!(user.attributes.validate_schema().is_err());
    println!("validated attributes: {:?}", user.attributes.inner());
    Ok(())
}
