use active_model_rs::{AttributeTracker, Dirty};

struct Person {
    name: AttributeTracker<Option<String>>,
    previous_name_change: Option<(Option<String>, Option<String>)>,
}

impl Default for Person {
    fn default() -> Self {
        Self {
            name: AttributeTracker::new(None),
            previous_name_change: None,
        }
    }
}

impl Person {
    fn name(&self) -> Option<&str> {
        self.name.get().as_deref()
    }

    fn set_name(&mut self, value: Option<String>) {
        self.name.set(value);
    }

    fn changes(&self) -> Option<(Option<String>, Option<String>)> {
        self.name
            .change()
            .map(|(from, to)| (from.clone(), to.clone()))
    }

    fn previous_changes(&self) -> Option<&(Option<String>, Option<String>)> {
        self.previous_name_change.as_ref()
    }

    fn save(&mut self) {
        self.changes_applied();
    }
}

impl Dirty for Person {
    fn is_changed(&self) -> bool {
        self.name.is_changed()
    }

    fn changed_attributes(&self) -> Vec<String> {
        self.is_changed()
            .then(|| vec!["name".to_owned()])
            .unwrap_or_default()
    }

    fn was_changed(&self, attribute: &str) -> bool {
        attribute == "name" && self.is_changed()
    }

    fn changes_applied(&mut self) {
        self.previous_name_change = self.changes();
        self.name.changes_applied();
    }

    fn clear_changes_information(&mut self) {
        self.name.changes_applied();
        self.previous_name_change = None;
    }

    fn restore_attributes(&mut self) {
        self.name.restore();
    }
}

fn main() {
    let mut person = Person::default();
    assert_eq!(person.name(), None);
    assert!(!person.is_changed());

    person.set_name(Some("bob".to_owned()));
    assert!(person.is_changed());
    assert_eq!(person.changed_attributes(), ["name"]);
    assert_eq!(person.changes(), Some((None, Some("bob".to_owned()))));
    person.save();

    person.set_name(Some("robert".to_owned()));
    person.save();
    assert_eq!(
        person.previous_changes(),
        Some(&(Some("bob".to_owned()), Some("robert".to_owned())))
    );
    println!("previous changes: {:?}", person.previous_changes());
}
