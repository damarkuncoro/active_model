# ActiveModel for Rust

A feature-complete, idiomatic Rust implementation of the **ActiveModel** pattern inspired by Rails `ActiveModel`.

`active_model` brings validations, error handling, change tracking (dirty attributes), model naming/conversions, serialization, and procedural derive macros to Rust structs.

---

## Features

- 🎯 **Validations Engine**: Built-in validators (`presence`, `absence`, `length`, `numericality`, `format` with Regex, `inclusion`, `exclusion`, `confirmation`) and custom validation support.
- 💬 **Rich Error Handling**: `Errors` collection with humanized messages (e.g. `"First name can't be blank"`), field error filtering, and hash conversion.
- 🔄 **Dirty Change Tracking**: `AttributeTracker<T>` wrapper and `Dirty` trait for tracking modified attributes, comparing original vs current values, and rollback/commit capabilities.
- 🏷️ **Model Naming & Conversions**: Automatic inflections for singular, plural, humanized names, `param_key`, `route_key`, `to_param()`, `to_key()`, and `to_partial_path()`.
- ⚡ **Procedural Derive Macro**: `#[derive(ActiveModel)]` to automatically generate validations, naming, conversions, and dirty tracking boilerplate.
- 📦 **Serde Integration**: Built-in serialization support via `ActiveModelSerializer`.

---

## Installation

Add `active_model` to your `Cargo.toml`:

```toml
[dependencies]
active_model = "0.1.0"
serde = { version = "1.0", features = ["derive"] }
```

---

## Quick Start

```rust
use active_model::prelude::*;
use serde::{Deserialize, Serialize};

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

fn main() {
    let invalid_user = User {
        id: 1,
        username: "al".to_string(),
        email: "invalid-email".to_string(),
        age: 15,
    };

    // Validation checks
    assert!(!invalid_user.is_valid());

    let errors = invalid_user.errors();
    println!("Errors: {:?}", errors.full_messages());
    // Outputs:
    // [
    //   "Username is too short (minimum is 3 characters)",
    //   "Email is invalid",
    //   "Age must be greater than or equal to 18"
    // ]

    // Model Naming & Route Conversions
    assert_eq!(User::model_name().singular, "user");
    assert_eq!(User::model_name().plural, "users");
    assert_eq!(invalid_user.to_param(), Some("1".to_string()));
}
```

---

## Detailed Modules

### 1. Validations (`active_model::validations`)

You can validate fields manually or via `#[derive(ActiveModel)]`:

- **Presence & Absence**:
  - `#[active_model(presence)]` / `#[active_model(absence)]`
- **Length**:
  - `#[active_model(length(min = 3, max = 20))]`
  - `#[active_model(length(exact = 10))]`
- **Numericality**:
  - `#[active_model(numericality(greater_than = 0.0, less_than_or_equal_to = 100.0))]`
- **Format**:
  - `#[active_model(format = r"^\d+$")]`

### 2. Error Collection (`active_model::Errors`)

```rust
use active_model::Errors;

let mut errors = Errors::new();
errors.add("first_name", "blank", "can't be blank");

assert_eq!(errors.on("first_name"), vec!["can't be blank"]);
assert_eq!(errors.full_messages(), vec!["First name can't be blank"]);
```

### 3. Change Tracking (`active_model::dirty`)

Track in-place changes to fields:

```rust
use active_model::dirty::AttributeTracker;

let mut name = AttributeTracker::new("Alice".to_string());
assert!(!name.is_changed());

name.set("Bob".to_string());
assert!(name.is_changed());
assert_eq!(name.get(), "Bob");
assert_eq!(name.original(), "Alice");
assert_eq!(name.change(), Some((&"Alice".to_string(), &"Bob".to_string())));

// Commit change
name.changes_applied();
assert!(!name.is_changed());
```

---

## Running Tests

Run the test suite using `cargo test`:

```bash
cargo test
```

---

## License

This project is licensed under the [MIT License](LICENSE).
