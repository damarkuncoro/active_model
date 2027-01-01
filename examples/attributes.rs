use active_model_rs::{AttributeKind, AttributeOrigin, AttributeSet, Dirty};
use serde_json::{json, Value};

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut attributes = AttributeSet::new();

    // Register typed attributes with defaults.
    attributes.register("age", AttributeKind::Integer, Some(json!(18)))?;
    attributes.register("email", AttributeKind::String, None)?;
    attributes.register("birthday", AttributeKind::Date, Some(json!("1995-03-20")))?;
    attributes.register("start_time", AttributeKind::Time, Some(json!("09:30")))?;
    attributes.register(
        "created_at",
        AttributeKind::DateTime,
        Some(json!("2026-02-03T10:15:30+07:00")),
    )?;
    attributes.register("scheduled_at", AttributeKind::DateTime, None)?;
    attributes.assign("scheduled_at", json!("2026-03-04T09:30:00.125"))?;
    assert_eq!(
        attributes.get("scheduled_at"),
        Some(&json!("2026-03-04T09:30:00.125Z"))
    );
    attributes.register("amount", AttributeKind::Decimal, Some(json!("12.3400")))?;
    attributes.register("payload", AttributeKind::Binary, Some(json!([0, 1, 255])))?;
    attributes.register_type("positive_integer", |value| {
        let integer = match value {
            Value::Number(number) => number.as_i64(),
            Value::String(string) => string.trim().parse::<i64>().ok(),
            _ => None,
        }
        .ok_or_else(|| String::from("expected an integer"))?;
        if integer <= 0 {
            return Err(String::from("must be greater than zero"));
        }
        Ok(json!(integer))
    });
    attributes.register_custom("retries", "positive_integer", Some(json!(3)))?;
    attributes.register_with_default("request_id", AttributeKind::String, || {
        json!(format!("req-{}", std::process::id()))
    })?;
    attributes.register_custom_with_user_default("retry_limit", "positive_integer", || json!(8))?;
    assert!(attributes.has_user_provided_default("retry_limit"));
    assert!(!attributes.was_user_provided("retry_limit"));

    // Normalize string values when they are assigned.
    attributes.normalize_with("email", false, |value| {
        Value::String(value.as_str().unwrap_or_default().trim().to_lowercase())
    })?;

    // Assignment casts the raw JSON input according to each registered type.
    attributes.assign("age", json!("21"))?;
    assert_eq!(attributes.get("age"), Some(&json!(21)));
    assert_eq!(
        attributes.attribute_before_type_cast("age"),
        Some(&json!("21"))
    );
    attributes.assign("retries", json!("5"))?;
    attributes.assign("email", json!("  USER@EXAMPLE.COM  "))?;

    let batch = serde_json::Map::from_iter([
        (String::from("age"), json!(22)),
        (String::from("email"), json!(" NEXT@EXAMPLE.COM ")),
    ]);
    attributes.assign_attributes(&batch)?;
    attributes.assign("age", json!("23"))?;

    assert_eq!(attributes.get("age"), Some(&json!(23)));
    assert_eq!(
        attributes.attribute_before_type_cast("age"),
        Some(&json!("23"))
    );
    assert_eq!(
        attributes.origin_for("age"),
        Some(AttributeOrigin::UserAssigned)
    );
    assert!(attributes.was_user_provided("age"));
    assert_eq!(attributes.get("email"), Some(&json!("next@example.com")));
    assert_eq!(
        attributes.type_for_attribute("age"),
        Some(AttributeKind::Integer)
    );
    assert_eq!(attributes.get("retries"), Some(&json!(5)));
    assert_eq!(
        attributes.type_name_for_attribute("retries"),
        Some("positive_integer")
    );
    println!("Birthday typed: {:?}", attributes.get_typed("birthday"));
    println!("Time typed: {:?}", attributes.get_typed("start_time"));
    println!("DateTime typed: {:?}", attributes.get_typed("created_at"));
    println!("Decimal typed: {:?}", attributes.get_typed("amount"));
    println!("Binary typed: {:?}", attributes.get_typed("payload"));

    println!("Changed keys: {:?}", attributes.changed_attributes());
    println!("Any changes? {}", attributes.is_changed());

    // Restore the values captured when the attributes were registered.
    attributes.restore_attributes();
    assert_eq!(attributes.get("age"), Some(&json!(18)));
    assert_eq!(
        attributes.attribute_before_type_cast("age"),
        Some(&json!(18))
    );
    assert_eq!(attributes.get("email"), Some(&Value::Null));

    // Assign another value and commit it as the new baseline.
    attributes.assign("age", json!(25))?;
    attributes.changes_applied();
    assert_eq!(
        attributes.attribute_before_type_cast("age"),
        Some(&json!(25))
    );
    assert!(!attributes.is_changed());

    println!("Committed attributes: {:?}", attributes.inner());
    Ok(())
}
