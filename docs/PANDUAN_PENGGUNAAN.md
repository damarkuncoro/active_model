# Panduan penggunaan `active_model_rs`

## 1. Tambahkan crate

Tambahkan dependency ke `Cargo.toml`:

```toml
[dependencies]
active_model_rs = "0.1.0"
serde = { version = "1.0", features = ["derive"] }
```

## 2. Impor API

Impor trait umum melalui prelude dan modul validator yang diperlukan:

```rust
use active_model_rs::prelude::*;
use active_model_rs::validations;
```

Validator juga tersedia dari root crate, misalnya `active_model_rs::validate_presence`.

## 3. Implementasikan validasi model

Crate ini tidak menghasilkan implementasi model otomatis. Implementasikan `Validate` dan panggil validator yang sesuai dengan aturan domain:

```rust
use active_model_rs::prelude::*;
use active_model_rs::validations;

struct User {
    username: String,
    age: u32,
}

impl Validate for User {
    fn validate(&self, errors: &mut Errors) {
        validations::presence::validate_presence("username", &self.username, errors, None);
        validations::length::validate_length(
            "username", &self.username, Some(3), None, None, errors, None,
        );
        validations::numericality::validate_numericality(
            "age", self.age, None, Some(18), None, None, None, errors, None,
        );
    }
}

fn main() {
    let user = User { username: "al".into(), age: 16 };
    assert!(!user.is_valid());
    assert_eq!(user.errors().len(), 2);
}
```

## 4. Pilih validator

| Kebutuhan | API |
|---|---|
| Nilai harus ada / kosong | `validate_presence`, `validate_absence` |
| Checkbox harus diterima atau nilai harus cocok dengan daftar | `validate_checkbox_acceptance`, `validate_acceptance` |
| Panjang string atau koleksi | `validate_length` |
| Nilai numerik melewati batas | `validate_numericality` |
| Angka harus integer, ganjil, atau genap | `validate_numericality_with_options` dan `NumericalityOptions` |
| Nilai harus cocok regex | `validate_format` |
| Nilai harus ada / tidak ada dalam daftar | `validate_inclusion`, `validate_exclusion` |
| Dua nilai konfirmasi harus sama | `validate_confirmation` |
| Perbandingan umum, termasuk `other_than` | `validate_comparison` dengan `ComparisonOptions` |

Untuk mengatur aturan per context dan kondisi, gunakan `ValidationSet` dan `ValidationRule`. Contoh lengkap ada di [`examples/validation_contexts.rs`](../examples/validation_contexts.rs).

Fungsi menerima `&mut Errors` dan menambahkan error ketika aturan gagal. Parameter pesan kustom tersedia pada validator yang mendukungnya.

## 5. Gunakan error

```rust,ignore
let errors = user.errors();
assert!(!errors.is_empty());
println!("{:?}", errors.full_messages());
```

`Errors` juga menyediakan `on`, `get`, `to_hash`, `inner`, `len`, dan `clear`.

## 6. Gunakan model API, builder, dan factory

`ActiveModelApi` dapat membuat model dari map attributes atau parameter yang sudah dipermit. Untuk deklarasi standar, `declare_active_model!` menghasilkan struct, schema, typed getter/setter, typed builder, dan implementasi validasi:

```rust
declare_active_model! {
    struct Contact {
        builder: ContactBuilder,
        attributes: {
            name: String => name, set_name, AttributeKind::String, None;
            email: String => email, set_email, AttributeKind::String, None;
        },
        validations: { presence: ["name", "email"] }
    }
}

let contact = Contact::builder()
    .name("Ayu")
    .email("ayu@example.test")
    .build_validated()?;
```

`ActiveModelBuilder<M>` cocok untuk map/dynamic attributes. `ModelFactory<M>` menyimpan baseline reusable untuk membangun beberapa instance. Keduanya mendukung permitted parameters dan validation context.

```bash
cargo run --example email_contact
cargo run --example active_model_api_edge_cases
```

## 7. Tambahkan kemampuan model lain

Implementasikan trait secara manual sesuai kebutuhan:

- `ActiveModelName` mengembalikan `ModelName` untuk tipe model.
- `Conversion` mengembalikan `to_key`; `to_param` memakai key tersebut.
- `Dirty` menentukan cara model melacak, menerapkan, dan membatalkan perubahan.
- `ActiveModel` menggabungkan trait di atas dengan `Validate`.
- `ActiveModelSerializer` tersedia otomatis untuk tipe Serde `Serialize`.

`validate_and_save` hanya memvalidasi lalu memanggil `changes_applied` jika valid. Method itu tidak menulis ke database.

Untuk data attribute dinamis, daftarkan tipe lalu pakai `assign` agar input dicast:

```rust
use active_model_rs::{AttributeKind, AttributeSet};
use serde_json::json;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut attributes = AttributeSet::new();
    attributes.register("age", AttributeKind::Integer, Some(json!(18)))?;
    attributes.assign("age", json!("21"))?;
    assert_eq!(attributes.get("age"), Some(&json!(21)));

    attributes.register("email", AttributeKind::String, None)?;
    attributes.normalize_with("email", false, |value| {
        json!(value.as_str().unwrap_or_default().trim().to_lowercase())
    })?;
    attributes.assign("email", json!(" USER@EXAMPLE.COM "))?;
    assert_eq!(attributes.get("email"), Some(&json!("user@example.com")));

    attributes.register("date", AttributeKind::Date, Some(json!("2026-02-03")))?;
    attributes.register("amount", AttributeKind::Decimal, Some(json!("12.3400")))?;
    attributes.register("bytes", AttributeKind::Binary, Some(json!([1, 2, 3])))?;
    println!("Typed date: {:?}", attributes.get_typed("date"));
    println!("Typed amount: {:?}", attributes.get_typed("amount"));
    println!("Typed bytes: {:?}", attributes.get_typed("bytes"));
    Ok(())
}
```

Tipe aplikasi dapat didaftarkan dengan `register_type`, lalu dipakai lewat `register_custom`. `register_with_default` menjalankan factory default ketika attribute didaftarkan. `assign_attributes` menerima object JSON dan menerapkan semua perubahan secara atomik: jika satu key gagal, seluruh object tidak diterapkan. `set` tetap menyediakan penulisan nilai JSON langsung. `assign` hanya bekerja untuk attribute yang sudah didaftarkan. `origin_for` membedakan `Default`, `UserAssigned`, dan `DirectSet`; `validate_schema` melaporkan key yang tidak terdaftar atau nilai yang gagal dicast.

Untuk memakai `AttributeSet` dari model, implementasikan `AttributeAccess`; method default-nya memberi akses baca/tulis dan mass assignment berbasis nama key. Schema turunan dapat menyalin definisi dan normalizer memakai `inherit_schema`. Kaitkan normalisasi ke lifecycle dengan override `Callbacks::normalize_attributes` yang memanggil `normalize_registered_attributes`, lalu gunakan `validate_with_callbacks`. Contoh lengkap ada di [`examples/attribute_schema.rs`](../examples/attribute_schema.rs).

Factory default dieksekusi saat registrasi, belum secara lazy. Akses dinamis tetap memakai nama key; `declare_attribute_accessors!`, `declare_model_attributes!`, dan `declare_active_model!` juga dapat menghasilkan accessor statis saat compile time. `register_required` dan `validate_schema` memeriksa required/nullability serta key/value schema. Aturan domain tetap dibuat dengan `Validate` atau `ValidationSet`.
`AttributeSet` juga mengimplementasikan `Dirty`: `changed_attributes` mengurutkan nama key yang berubah, `changes_applied` menetapkan baseline baru, dan `restore_attributes` memulihkan baseline.

## 8. Jalankan pemeriksaan pengembangan

```bash
cargo check --all-targets
cargo test
```

Lihat [dokumentasi API 5W1H](../DOCUMENTATION.md) untuk fungsi dan trait per modul.
Contoh alur aplikasi ada di [studi kasus per modul](./studi_kasus/README.md).
Relasi foreign-key in-memory dijelaskan di [modul associations](./modul/associations.md).
