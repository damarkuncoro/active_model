use active_model_rs::{Error, Errors};
use serde_json::json;
use std::collections::HashMap;

fn main() {
    let mut duplicate_errors = Errors::new();
    duplicate_errors.add("email", "invalid", "is invalid");
    duplicate_errors.add("email", "invalid", "is invalid");
    assert_eq!(duplicate_errors.deduplicate(), 1);
    assert_eq!(duplicate_errors.len(), 1);

    let mut errors = Errors::new();
    errors.add("email", "invalid", "is invalid");
    errors.add_raw(Error::new("base", "blocked", "account is disabled"));
    assert_eq!(errors.iter().count(), 2);
    assert_eq!(errors.size(), errors.len());
    assert_eq!((&errors).into_iter().count(), 2);
    assert_eq!(errors.clone().into_iter().count(), 2);
    let mut mutable_errors = errors.clone();
    for error in &mut mutable_errors {
        error.message.push('!');
    }
    assert_eq!(mutable_errors.iter().next().unwrap().message, "is invalid!");

    println!("Field errors: {:?}", errors.on("email"));
    println!("Full messages: {:?}", errors.full_messages());
    assert_eq!(errors.to_a(), errors.full_messages());
    assert_eq!(errors.messages(), errors.to_hash());
    println!("Grouped errors: {:?}", errors.to_hash());
    assert_eq!(
        errors.to_hash_with_full_messages()["email"],
        vec!["Email is invalid"]
    );
    assert_eq!(errors.as_json(false)["email"][0], "is invalid");
    assert_eq!(errors.as_json(true)["email"][0], "Email is invalid");
    println!("Problem fields: {:?}", errors.attribute_names());
    println!("Email is invalid? {}", errors.added("email", "invalid"));
    assert!(errors.added_message("email", "is invalid"));
    println!("Removed email errors: {:?}", errors.delete("email"));

    errors.add("email", "invalid", "is invalid");
    errors.add("email", "blank", "can't be blank");
    errors.add_with_options(
        "email",
        "too_short",
        "is too short",
        HashMap::from([(String::from("count"), json!(3))]),
    );
    let count = HashMap::from([(String::from("count"), json!(3))]);
    assert_eq!(
        errors
            .where_options("email", Some("too_short"), &count)
            .len(),
        1
    );
    assert_eq!(errors.where_error("email", None, &count).len(), 1);
    assert_eq!(
        errors
            .where_error("email", Some("blank"), &HashMap::new())
            .len(),
        1
    );
    assert!(errors.added_with_options("email", "too_short", &count));
    let too_short = errors.where_kind("email", "too_short")[0];
    assert!(too_short.matches("email", Some("too_short"), &count));
    assert!(too_short.strict_matches("email", "too_short", &count));
    assert_eq!(too_short.detail().error, "too_short");
    assert!(errors.strictly_added_with_options("email", "too_short", &count));
    assert!(errors.include_attribute("email"));
    println!(
        "Removed one kind: {:?}",
        errors.delete_kind("email", "invalid")
    );
    println!(
        "Remaining email messages: {:?}",
        errors.messages_for("email")
    );
    println!("Grouped by attribute: {:?}", errors.group_by_attribute());
}
