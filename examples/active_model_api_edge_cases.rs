use active_model_rs::{ActiveModelApi, AttributeAccess, AttributeKind, AttributeSet, ValuesAt};
use serde_json::{json, Map, Value};

struct Account {
    attributes: AttributeSet,
}

impl Default for Account {
    fn default() -> Self {
        let mut attributes = AttributeSet::new();
        attributes
            .register("email", AttributeKind::String, None)
            .expect("schema is valid");
        Self { attributes }
    }
}

impl AttributeAccess for Account {
    fn attribute_set(&self) -> &AttributeSet {
        &self.attributes
    }

    fn attribute_set_mut(&mut self) -> &mut AttributeSet {
        &mut self.attributes
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let empty = Account::from_attributes(None)?;
    assert_eq!(empty.read_attribute("email"), Some(&Value::Null));
    assert_eq!(
        empty.values_at(&["missing", "email"]),
        vec![None, Some(&Value::Null)]
    );

    let invalid = Map::<String, Value>::from_iter([("unknown".to_owned(), json!(true))]);
    assert!(Account::from_attributes(Some(&invalid)).is_err());
    println!("Empty initialization and invalid assignment behaved as expected");
    Ok(())
}
