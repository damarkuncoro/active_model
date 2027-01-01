# active_model_rs

A single-crate Rust library inspired by the model-facing parts of Rails Active Model. It provides validation helpers, error collections, model naming, conversion traits, attribute tracking, callbacks, and Serde serialization support. Models implement the traits they need; there is no derive macro.

## Project overview: 5W1H

### What is it?

`active_model_rs` is a set of reusable building blocks for Rust structs that need model behavior. It does not provide a database layer or generate model implementations. A form object, API input type, or other temporary model can validate and expose attributes without becoming a database record.

### Why use it?

It gives applications a shared API for typed attributes, mass assignment, validation results, human-readable errors, model naming, conversion to keys and parameters, serialization, and tracking attribute changes.

### Who is it for?

It is for Rust application developers who want Active Model-style behavior on their own structs, especially when keeping the model independent from a database framework.

### When should I use it?

Use it when a struct needs validation or model conventions without requiring an ORM. Typical uses include validating form submissions before sending an email, checking API input, and preparing an object for serialization. Use the specific modules directly when only a validator or error collection is needed.

### Where does it fit?

The crate sits beside application model structs. The application owns the struct and its trait implementations; `active_model_rs` supplies the traits and helper functions. Rails Active Model source used as a reference is in [`docs/referensi/activemodel`](docs/referensi/activemodel).

### How do I use it?

Add the crate, declare or implement the model's attributes, and implement `Validate` or declare model validation rules. Use `ActiveModelBuilder` for one instance or `ModelFactory` when several instances share default values. Implement `ActiveModelName`, `Dirty`, and `Conversion` when the model needs those capabilities. Implement `ActiveModel` to combine those traits.

## Installation

```toml
[dependencies]
active_model_rs = "0.1.0"
serde = { version = "1.0", features = ["derive"] }
```

## Quick start: validation

```rust
use active_model_rs::prelude::*;
use active_model_rs::validations;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
struct User {
    username: String,
    email: String,
    age: u32,
}

impl Validate for User {
    fn validate(&self, errors: &mut Errors) {
        validations::presence::validate_presence("username", &self.username, errors, None);
        validations::length::validate_length(
            "username", &self.username, Some(3), None, None, errors, None,
        );
        validations::format::validate_format(
            "email", &self.email, r"^[^@\s]+@[^@\s]+$", errors, None,
        );
        validations::numericality::validate_numericality(
            "age", self.age, None, Some(18), None, None, None, errors, None,
        );
    }
}

fn main() {
    let user = User {
        username: "al".into(),
        email: "invalid-email".into(),
        age: 15,
    };
    assert!(!user.is_valid());
    assert_eq!(user.errors().len(), 3);
}
```

## Quick start: a form object

This example uses a model with no database dependency. Attribute accessors and the presence rule are declared once, then the generic builder assigns values and validates the model.

```rust
use active_model_rs::{AttributeKind, ModelFactory};

active_model_rs::declare_active_model! {
    struct EmailContact {
        builder: EmailContactBuilder,
        attributes: {
            name: String => name, set_name, AttributeKind::String, None;
            email: String => email, set_email, AttributeKind::String, None;
            message: String => message, set_message, AttributeKind::String, None;
        },
        validations: {
            presence: ["name", "email", "message"]
        }
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let contact = EmailContact::builder()
        .name("David")
        .email("david@example.com")
        .message("Hello World")
        .build_validated()?;

    assert_eq!(contact.name().as_deref(), Some("David"));

    let factory = ModelFactory::<EmailContact>::new()
        .set_attribute("name", "David")
        .set_attribute("email", "david@example.com")
        .set_attribute("message", "Hello World");
    let second_contact = factory.build_validated()?;
    assert_eq!(second_contact.email().as_deref(), Some("david@example.com"));
    Ok(())
}
```

`declare_active_model!` creates the struct, schema, accessors, typed builder, and validation implementation in one declaration. The generated builder exposes only declared fields, so misspelled field names are compile errors. `ActiveModelBuilder` remains available for dynamic maps and runtime attribute names. Both it and `ModelFactory` work with any model implementing `ActiveModelApi`; validated build methods also require `Validate`. Assignment checks the registered schema and casts values before validation.

Errors identify the stage that failed: unpermitted input returns `AttributeAssignmentError`, unknown keys or failed casts return `AttributeError`, and model rule failures return `ModelBuildError::Validation`.

## Main modules

- `associations`: typed foreign-key wrappers (`BelongsTo`, `HasOne`, `HasMany`), explicit in-memory lookup indexes (`AssociationIndex`), and Serde support for keys.
- `validations`: presence, absence, acceptance, length, numericality, format, inclusion, exclusion, confirmation, and comparison helpers.
- `errors`: collect errors, attach structured options, import nested errors, query by attribute, render localized full messages, or convert to a hash.
- `dirty`: `AttributeTracker<T>` tracks one value; `AttributeSet` tracks changes per key. For model structs, implement the `Dirty` trait yourself.
- `naming`: `ModelName` builds naming fields from a type name; implement `ActiveModelName` to associate it with a model.
- `conversion`: implement `Conversion` to provide a model key; default methods derive `to_param` and partial paths.
- `serialization`: JSON and XML serializers for Serde types, with field selection and nested JSON/XML include options.
- `attributes`: `AttributeSet` with built-in JSON, string, integer, float, boolean, date, time, datetime, decimal, and binary types; custom registered types; typed accessors; mass assignment protection; defaults; normalizers; and per-key dirty tracking.
- `model`: `ActiveModelApi` initialization, generic `ActiveModelBuilder`, reusable `ModelFactory`, and typed build/validation errors.
- `callbacks`: callback hooks that models can implement and invoke explicitly.
- `secure_password`: BCrypt digest creation, authentication, confirmation, challenge, and password-length validation.

`ActiveModel::validate_and_save` validates and marks dirty changes as applied when validation succeeds. It does not persist data; persistence belongs to the application or its database layer.

Active Model and Active Record have different roles: this crate provides model-facing behavior, while database persistence and ORM features stay in the application's database layer.

## Development

```bash
cargo check --all-targets
cargo test
```

## Documentation

- [Panduan penggunaan](docs/PANDUAN_PENGGUNAAN.md)
- [Dokumentasi setiap modul](docs/modul/README.md)
- [Studi kasus per modul](docs/studi_kasus/README.md)
- [Indeks dokumentasi](docs/README.md)
- [ERD konseptual](docs/ERD.md)
- [Dokumentasi API dengan 5W1H](DOCUMENTATION.md)
- [Source Rails Active Model yang menjadi referensi](docs/referensi/activemodel)

## Examples

Contoh runnable tersedia per modul:

| Contoh | Fokus | Jalankan |
|---|---|---|
| `basic` | Validasi dan atribut bertipe | `cargo run --example basic` |
| `validations` | Validator langsung, comparison, dan numericality rules | `cargo run --example validations` |
| `validation_contexts` | Rule set, context, kondisi, dan callback validation | `cargo run --example validation_contexts` |
| `validation_options` | Opsi rule umum, pesan interpolasi, strict mode, target dinamis, numeric string, dan acceptance virtual | `cargo run --example validation_options` |
| `validation_methods` | Padanan `validate`, `validates`, strict, reusable validator, dan per-attribute callback | `cargo run --example validation_methods` |
| `validation_parity` | Keluaran validator Rust yang dibandingkan dengan Ruby ActiveModel | `scripts/validation_parity.sh` |
| `errors` | Koleksi dan full message error | `cargo run --example errors` |
| `dirty` | AttributeTracker dan dirty tracking per key | `cargo run --example dirty` |
| `attributes` | Casting, normalisasi, defaults, restore, dan commit | `cargo run --example attributes` |
| `attribute_assignment` | Assignment bertahap ke atribut terdaftar, tanpa mengubah field lain | `cargo run --example attribute_assignment` |
| `attribute_schema` | AttributeAccess, default factory, asal nilai, schema turunan, dan normalisasi pada validation lifecycle | `cargo run --example attribute_schema` |
| `attribute_accessors` | Deklarasi schema, Default, AttributeAccess, serta getter/setter bertipe | `cargo run --example attribute_accessors` |
| `attribute_aliases` | Alias getter/setter seperti `alias_attribute` | `cargo run --example attribute_aliases` |
| `mass_assignment_protection` | Menolak mass assignment yang belum di-whitelist | `cargo run --example mass_assignment_protection` |
| `active_model_api` / `active_model_api_edge_cases` | Inisialisasi map, slice, values_at, dan kegagalan key tidak terdaftar | `cargo run --example active_model_api_edge_cases` |
| `active_model_api_guide` | Alur EmailContact: assignment, to_model, naming, translation, validasi | `cargo run --example active_model_api_guide` |
| `email_contact` | Form object tanpa database, builder/factory generik, strong parameters, dan validasi | `cargo run --example email_contact` |
| `active_model_relationships` | Relasi struct model nested, validasi nested, dan error path bertingkat | `cargo run --example active_model_relationships` |
| `associations` | Foreign-key references bertipe dan lookup `belongs_to`/`has_one`/`has_many` in-memory | `cargo run --example associations` |
| `errors_dirty_edge_cases` | Metadata error dan Dirty API per attribute | `cargo run --example errors_dirty_edge_cases` |
| `secure_password` / `secure_password_edge_cases` | BCrypt, autentikasi, dan validasi edge case | `cargo run --example secure_password_edge_cases` |
| `naming` | ModelName dan infleksi dasar | `cargo run --example naming` |
| `conversion` | Key, param, dan partial path | `cargo run --example conversion` |
| `model` | Trait composition dan lifecycle ActiveModel | `cargo run --example model` |
| `serialization` | JSON Serde helper | `cargo run --example serialization` |
| `nested_serialization` | Nested JSON association dan filtering array rekursif | `cargo run --example nested_serialization` |
| `xml_serialization` | XML escaping, type markers, filter field, nested include/method | `cargo run --example xml_serialization` |
| `callbacks` | Callback trait yang dipanggil secara eksplisit | `cargo run --example callbacks` |
| `lifecycle_callbacks` | Callback event before/around/after dan abort chain | `cargo run --example lifecycle_callbacks` |

## License

MIT. See [LICENSE](LICENSE).
