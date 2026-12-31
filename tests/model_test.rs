use active_model::prelude::*;
use active_model::serialization::ActiveModelSerializer;
use serde::{Deserialize, Serialize};

#[test]
fn test_errors_collection() {
    let mut errors = Errors::new();
    assert!(errors.is_empty());

    errors.add("first_name", "blank", "can't be blank");
    errors.add("email", "invalid", "is invalid");

    assert_eq!(errors.len(), 2);
    assert_eq!(errors.on("first_name"), vec!["can't be blank"]);
    assert_eq!(
        errors.full_messages(),
        vec!["First name can't be blank", "Email is invalid"]
    );

    let hash = errors.to_hash();
    assert_eq!(hash.get("first_name").unwrap(), &vec!["can't be blank".to_string()]);
}

#[test]
fn test_validations_built_in() {
    let mut errors = Errors::new();

    let name = "";
    active_model::validations::presence::validate_presence("name", &name, &mut errors, None);
    assert_eq!(errors.len(), 1);
    assert_eq!(errors.on("name"), vec!["can't be blank"]);

    let age = 15;
    active_model::validations::numericality::validate_numericality(
        "age",
        age,
        Some(18),
        None,
        None,
        None,
        None,
        &mut errors,
        None,
    );
    assert_eq!(errors.len(), 2);

    let email = "invalid_email";
    active_model::validations::format::validate_format("email", email, r"^[^@\s]+@[^@\s]+$", &mut errors, None);
    assert_eq!(errors.len(), 3);
}

#[test]
fn test_dirty_attribute_tracker() {
    let mut tracker = AttributeTracker::new("John".to_string());
    assert!(!tracker.is_changed());
    assert_eq!(tracker.get(), "John");
    assert_eq!(tracker.original(), "John");

    tracker.set("Johnny".to_string());
    assert!(tracker.is_changed());
    assert_eq!(tracker.get(), "Johnny");
    assert_eq!(tracker.original(), "John");
    assert_eq!(tracker.change(), Some((&"John".to_string(), &"Johnny".to_string())));

    tracker.changes_applied();
    assert!(!tracker.is_changed());
    assert_eq!(tracker.original(), "Johnny");

    tracker.set("Jack".to_string());
    assert!(tracker.is_changed());
    tracker.restore();
    assert!(!tracker.is_changed());
    assert_eq!(tracker.get(), "Johnny");
}

#[test]
fn test_model_name() {
    let name = ModelName::new("BlogPost");
    assert_eq!(name.name, "BlogPost");
    assert_eq!(name.singular, "blog_post");
    assert_eq!(name.plural, "blog_posts");
    assert_eq!(name.element, "blog_post");
    assert_eq!(name.human, "Blog post");
    assert_eq!(name.param_key, "blog_post");
    assert_eq!(name.route_key, "blog_posts");

    let person = ModelName::new("Person");
    assert_eq!(person.plural, "persons");
}

#[derive(Debug, Clone, Serialize, Deserialize, ActiveModel)]
pub struct User {
    pub id: u64,
    #[active_model(presence, length(min = 3))]
    pub username: String,
    #[active_model(format = r"^[^@\s]+@[^@\s]+$")]
    pub email: String,
    #[active_model(numericality(greater_than_or_equal_to = 18.0))]
    pub age: u32,
}

#[test]
fn test_derive_active_model() {
    let invalid_user = User {
        id: 1,
        username: "ab".to_string(),
        email: "bad_email".to_string(),
        age: 15,
    };

    assert!(!invalid_user.is_valid());
    let errors = invalid_user.errors();
    assert_eq!(errors.len(), 3);
    assert_eq!(User::model_name().singular, "user");
    assert_eq!(invalid_user.to_key(), Some(vec!["1".to_string()]));
    assert!(invalid_user.persisted());

    let valid_user = User {
        id: 2,
        username: "alice".to_string(),
        email: "alice@example.com".to_string(),
        age: 25,
    };

    assert!(valid_user.is_valid());
    assert!(valid_user.errors().is_empty());

    let json = valid_user.to_json_string().unwrap();
    assert!(json.contains("alice@example.com"));
}
