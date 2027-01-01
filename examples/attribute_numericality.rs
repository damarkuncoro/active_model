use active_model_rs::{
    validate_attribute_numericality, AttributeAccess, AttributeKind, AttributeSet, Errors,
    NumericalityOptions,
};
use serde_json::json;

struct Form {
    attributes: AttributeSet,
}

impl AttributeAccess for Form {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut form = Form {
        attributes: AttributeSet::new(),
    };
    form.attributes
        .register("age", AttributeKind::String, None)?;
    form.attributes.assign("age", json!("19"))?;

    let options = NumericalityOptions {
        greater_than: Some(18.0),
        only_integer: true,
        ..Default::default()
    };
    let mut errors = Errors::new();
    validate_attribute_numericality(&form, "age", options, &mut errors, None);
    assert!(errors.is_empty());

    form.attributes.assign("age", json!("19.5"))?;
    let mut errors = Errors::new();
    validate_attribute_numericality(&form, "age", options, &mut errors, None);
    assert!(errors.added("age", "not_an_integer"));
    println!(
        "Raw age {:?}; validation errors {:?}",
        form.attributes.attribute_before_type_cast("age"),
        errors.full_messages()
    );
    Ok(())
}
