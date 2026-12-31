use active_model_rs::{Error, Errors};

fn main() {
    let mut errors = Errors::new();
    errors.add("email", "invalid", "is invalid");
    errors.add_raw(Error::new("base", "blocked", "account is disabled"));

    println!("Field errors: {:?}", errors.on("email"));
    println!("Full messages: {:?}", errors.full_messages());
    println!("Grouped errors: {:?}", errors.to_hash());
    println!("Problem fields: {:?}", errors.attribute_names());
    println!("Email is invalid? {}", errors.added("email", "invalid"));
    println!("Removed email errors: {:?}", errors.delete("email"));

    errors.add("email", "invalid", "is invalid");
    errors.add("email", "blank", "can't be blank");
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
