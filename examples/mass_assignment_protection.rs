use active_model_rs::{
    assign_parameters, AttributeAccess, AttributeAssignmentError, AttributeKind,
    AttributeParameters, AttributeSet,
};
use serde_json::{json, Map, Value};

struct Profile {
    attributes: AttributeSet,
}

impl Default for Profile {
    fn default() -> Self {
        let mut attributes = AttributeSet::new();
        attributes
            .register("display_name", AttributeKind::String, None)
            .expect("schema is valid");
        attributes
            .register("admin", AttributeKind::Boolean, Some(json!(false)))
            .expect("schema is valid");
        Self { attributes }
    }
}

impl AttributeAccess for Profile {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let submitted = Map::<String, Value>::from_iter([
        ("display_name".to_owned(), json!("Ayu")),
        ("admin".to_owned(), json!(true)),
    ]);
    let unsafe_parameters = AttributeParameters::unpermitted(submitted.clone());
    let mut profile = Profile::default();
    assert_eq!(
        assign_parameters(&mut profile, &unsafe_parameters),
        Err(AttributeAssignmentError::ForbiddenAttributes)
    );
    assert_eq!(profile.read_attribute("admin"), Some(&json!(false)));

    let permitted = AttributeParameters::unpermitted(submitted).permit(["display_name"]);
    assign_parameters(&mut profile, &permitted)?;
    assert_eq!(profile.read_attribute("display_name"), Some(&json!("Ayu")));
    assert_eq!(profile.read_attribute("admin"), Some(&json!(false)));
    println!("Assigned safe attributes: {:?}", profile.attributes.inner());
    Ok(())
}
