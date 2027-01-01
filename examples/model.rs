use active_model_rs::prelude::*;
use active_model_rs::validations::presence::validate_presence;

struct User {
    id: Option<u64>,
    name: String,
    changed: bool,
}

impl ActiveModelName for User {
    fn model_name() -> ModelName {
        ModelName::new("User")
    }
}

impl Validate for User {
    fn validate(&self, errors: &mut Errors) {
        validate_presence("name", &self.name, errors, None);
    }
}

impl Dirty for User {
    fn is_changed(&self) -> bool {
        self.changed
    }

    fn changed_attributes(&self) -> Vec<String> {
        if self.changed {
            vec![String::from("name")]
        } else {
            Vec::new()
        }
    }

    fn was_changed(&self, attribute: &str) -> bool {
        self.changed && attribute == "name"
    }

    fn changes_applied(&mut self) {
        self.changed = false;
    }

    fn clear_changes_information(&mut self) {
        self.changed = false;
    }

    fn restore_attributes(&mut self) {
        self.name.clear();
        self.changed = false;
    }
}

impl Conversion for User {
    fn is_persisted(&self) -> bool {
        self.id.is_some()
    }

    fn to_key(&self) -> Option<Vec<String>> {
        self.id.map(|id| vec![id.to_string()])
    }
}

impl ActiveModel for User {}

fn main() {
    let mut user = User {
        id: Some(7),
        name: String::from("Ayu"),
        changed: true,
    };

    println!("Model: {}", User::model_name().human);
    println!("Persisted: {}", user.persisted());
    println!("Changed: {:?}", user.changed_attributes());
    println!("Validation/save result: {:?}", user.validate_and_save());
    println!("Dirty after apply: {}", user.is_changed());
}
