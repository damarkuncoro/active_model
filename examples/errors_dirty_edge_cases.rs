use active_model_rs::{AttributeKind, AttributeSet, Dirty, Errors};
use serde_json::json;
use std::collections::HashMap;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut errors = Errors::new();
    errors.add_with_options(
        "title",
        "too_short",
        "is too short",
        HashMap::from([(String::from("count"), json!(3))]),
    );
    assert_eq!(errors.details()["title"][0].error, "too_short");
    assert_eq!(errors.details()["title"][0].options["count"], json!(3));

    let mut attributes = AttributeSet::new();
    attributes.register("title", AttributeKind::String, Some(json!("Draft")))?;
    attributes.register("status", AttributeKind::String, Some(json!("open")))?;
    attributes.assign("title", json!("Published"))?;
    assert_eq!(attributes.attribute_was("title"), Some(&json!("Draft")));
    assert_eq!(
        attributes.attribute_change("title"),
        Some((json!("Draft"), json!("Published")))
    );
    assert!(attributes.attribute_changed_from_to("title", &json!("Draft"), &json!("Published")));
    assert!(attributes.attribute_changed(
        "title",
        Some(&json!("Draft")),
        Some(&json!("Published"))
    ));
    assert!(attributes.attribute_changed("title", None, Some(&json!("Published"))));
    assert!(!attributes.attribute_changed("title", Some(&json!("Draft")), Some(&json!("Final"))));
    assert_eq!(attributes.changed_values()["title"], json!("Draft"));
    attributes.restore_attribute("title");
    assert_eq!(attributes.get("title"), Some(&json!("Draft")));

    attributes.assign("title", json!("Final"))?;
    attributes.assign("status", json!("closed"))?;
    attributes.clear_attribute_changes(&["title", "status"]);
    assert!(attributes.changes().is_empty());
    attributes.assign("title", json!("Saved"))?;
    attributes.changes_applied();
    assert_eq!(
        attributes.previous_changes()["title"],
        (json!("Final"), json!("Saved"))
    );
    assert_eq!(
        attributes.attribute_previous_change("title"),
        Some(&(json!("Final"), json!("Saved")))
    );
    assert_eq!(
        attributes.attribute_previously_was("title"),
        Some(&json!("Final"))
    );
    assert!(attributes.attribute_previously_changed(
        "title",
        Some(&json!("Final")),
        Some(&json!("Saved"))
    ));
    assert!(!attributes.attribute_previously_changed("title", None, Some(&json!("Published"))));

    attributes.set("title", json!("Edited in place"));
    assert_eq!(
        attributes.attribute_change("title"),
        Some((json!("Saved"), json!("Edited in place")))
    );
    println!("Error details and per-attribute dirty operations succeeded");
    Ok(())
}
