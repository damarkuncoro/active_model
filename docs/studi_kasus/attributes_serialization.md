# Studi kasus: atribut dinamis dan serialisasi JSON

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Menyimpan nilai JSON bernama dan mengubah struct Serde menjadi JSON. | Memisahkan data tambahan dari field statis dan menyediakan representasi JSON. | Pemakai model. | Saat metadata dinamis atau payload JSON dibutuhkan. | `attributes::AttributeSet` dan `serialization::ActiveModelSerializer`. | Gunakan `serde_json::Value` di AttributeSet dan derive Serde pada struct aplikasi. |

## Contoh

```rust
use active_model_rs::{
    AttributeKind, AttributeSet, ActiveModelSerializer, SerializationOptions,
};
use serde::Serialize;
use serde_json::json;

#[derive(Serialize)]
struct Profile {
    name: String,
}

fn main() {
    let mut extra = AttributeSet::new();
    extra.set("timezone", json!("Asia/Jakarta"));
    assert_eq!(extra.get("timezone"), Some(&json!("Asia/Jakarta")));

    extra.register("age", AttributeKind::Integer, Some(json!(18))).unwrap();
    extra.assign("age", json!("21")).unwrap();
    assert_eq!(extra.get("age"), Some(&json!(21)));

    extra.register_type("positive_integer", |value| {
        let number = value.as_i64().ok_or_else(|| String::from("expected an integer"))?;
        if number <= 0 {
            return Err(String::from("must be positive"));
        }
        Ok(json!(number))
    });
    extra.register_custom("retries", "positive_integer", Some(json!(3))).unwrap();
    extra.assign("retries", json!(5)).unwrap();

    extra.register("email", AttributeKind::String, None).unwrap();
    extra
        .normalize_with("email", false, |value| {
            json!(value.as_str().unwrap_or_default().trim().to_lowercase())
        })
        .unwrap();

    extra.register("birthday", AttributeKind::Date, Some(json!("1995-03-20"))).unwrap();
    extra.register("amount", AttributeKind::Decimal, Some(json!("12.3400"))).unwrap();
    extra.register("payload", AttributeKind::Binary, Some(json!([0, 1, 255]))).unwrap();
    println!("Typed date: {:?}", extra.get_typed("birthday"));
    println!("Typed decimal: {:?}", extra.get_typed("amount"));
    println!("Typed bytes: {:?}", extra.get_typed("payload"));

    let batch = serde_json::Map::from_iter([
        (String::from("age"), json!(22)),
        (String::from("email"), json!("ayu@example.com")),
    ]);
    extra.assign_attributes(&batch).unwrap();
    assert_eq!(extra.changed_attributes(), vec!["age", "email"]);
    extra.restore_attributes();
    assert_eq!(extra.get("age"), Some(&json!(18)));
    assert_eq!(extra.get("email"), Some(&serde_json::Value::Null));
    extra.assign("email", json!(" USER@EXAMPLE.COM ")).unwrap();
    assert_eq!(extra.get("email"), Some(&json!("user@example.com")));

    let profile = Profile { name: String::from("Ayu") };
    let json = profile.to_json_string().unwrap();
    assert!(json.contains("Ayu"));
    let only_name = ["name"];
    let selected = profile
        .as_json_with(SerializationOptions {
            only: Some(&only_name),
            except: &[],
        })
        .unwrap();
    assert_eq!(selected.as_object().unwrap().len(), 1);
}
```

## Deklarasi schema pada model

`AttributeSet` menyediakan deklarasi attribute berbasis key. Implementasikan `AttributeAccess` pada model agar model mendapat `read_attribute`, `write_attribute`, dan `assign_attributes`. Factory default berjalan saat registrasi. `register_with_user_default` menandai factory tersebut sebagai `UserProvidedDefault`, terpisah dari default schema, assignment pengguna, dan direct set.

Schema dapat diperiksa dengan `validate_schema`. Untuk schema turunan, panggil `inherit_schema` secara eksplisit; definisi dan normalizer disalin, tetapi nilai milik instance induk tidak. Normalisasi lifecycle juga opt-in pada model: override `Callbacks::normalize_attributes` untuk memanggil `normalize_registered_attributes`, lalu gunakan `validate_with_callbacks`.

Implementasi `AttributeSet` menyimpan state dan mendeklarasikan modul-metodenya di `src/attributes/attribute_set/`; setiap metode inherent memiliki file sendiri. Operasi registrasi memakai helper `register_definition` bersama agar built-in type dan custom type tidak mengulang alur casting/default. Implementasi `Dirty` dikumpulkan dalam `dirty.rs` karena Rust mengharuskan semua method trait berada dalam satu blok `impl`.

Jalankan demonstrasi lengkap dengan `cargo run --example attribute_schema`.

## API utama

- `AttributeSet::register`, `register_with_default`, `register_type`, `register_custom`, `register_custom_with_default`, `assign`, dan `assign_attributes` mengelola definisi serta casting typed attribute.
- `AttributeSet::register_required` menandai key wajib dan non-null; `validate_schema` sekarang melaporkan field wajib yang masih null beserta nilai yang melanggar caster.
- `register_custom_with_user_default` memberi factory default yang sama untuk custom type dan menandai origin `UserProvidedDefault`.
- `origin_for` / `was_user_provided` membaca asal nilai; `validate_schema` memeriksa key yang tidak terdaftar dan nilai yang tidak cocok dengan caster.
- `has_user_provided_default` memeriksa apakah nilai awal berasal dari factory aplikasi; `was_user_provided` tetap hanya true untuk assignment pengguna.
- `inherit_schema` menyalin definisi attribute dan normalizer dari schema induk. Pemanggilannya eksplisit karena Rust tidak punya pewarisan class dinamis.
- `AttributeAccess` menyediakan akses model dan mass assignment berbasis nama key, termasuk `attribute_names()` yang mengembalikan nama schema terurut.
- `declare_attribute_accessors!` menghasilkan getter/setter bertipe statis yang memakai casting `AttributeSet`; jalankan `cargo run --example attribute_accessors`.
- `declare_model_attributes!` menggabungkan schema, `Default`, `AttributeAccess`, dan accessor bertipe dalam deklarasi yang sama. Bentuk `builder BuilderName` juga menghasilkan fluent builder yang hanya menerima field terdaftar.
- `declare_attribute_aliases!` menghasilkan alias accessor statis yang meneruskan ke getter/setter utama; jalankan `cargo run --example attribute_aliases`.
- `type_for_attribute` dan `type_name_for_attribute` membaca tipe yang terdaftar.
- `AttributeSet::normalize_with` mendaftarkan normalizer yang diterapkan saat typed assignment. Hubungkan ke validasi dengan mengimplementasikan `Callbacks::normalize_attributes` dan memanggil `normalize_registered_attributes`.
- `AttributeSet::normalize_attribute` menerapkan normalizer pada nilai tersimpan yang sudah ada.
- `AttributeSet::set`, `get`, `remove`, dan `inner` mengelola map nilai JSON secara langsung.
- `AttributeSet::attributes` dan `AttributeAccess::attributes` menyediakan akses map bernama seperti `ActiveModel::Attributes#attributes`.
- `AttributeSet` mengimplementasikan `Dirty` untuk melihat perubahan per key, menerapkan baseline, atau restore.
- `changes`, `changed_values`, `attribute_was`, dan `attribute_change` membaca nilai awal dan perubahan saat ini; `previous_changes` menyimpan perubahan dari `changes_applied` terakhir.
- `attribute_changed` menerima filter `from`/`to` opsional untuk perubahan belum di-commit; `attribute_changed_from_to`, `attribute_previous_change`, dan `attribute_previously_was` memeriksa transisi spesifik saat ini atau commit sebelumnya.
- `attribute_previously_changed(name, from, to)` memeriksa perubahan commit terakhir dengan syarat `from` dan/atau `to` opsional, seperti opsi pada Rails `attribute_previously_changed?`.
- `restore_attribute` memulihkan satu key, `clear_attribute_change` menetapkan baseline satu key, `clear_attribute_changes(&[...])` melakukan hal yang sama untuk beberapa key, dan `clear_changes_information` menghapus current serta previous change history.
- `as_json` menghasilkan `serde_json::Value` untuk semua tipe yang mengimplementasikan Serde `Serialize`.
- `serializable_hash` dan varian `serializable_hash_with_*` menyediakan padanan nama API Rails untuk map terserialisasi, filter field, include nested, dan nilai method hasil hitung.
- `as_json_with_root` dan `to_json_string_with_root` membungkus payload pada key root yang ditentukan caller.
- `to_json_string` menghasilkan string JSON.
- `as_json_with` dan `to_json_string_with` dapat memilih field memakai `only`/`except` di object teratas.
- `ExtendedSerializationOptions` menambahkan filter nested `include` dan nilai field `methods` yang dihitung oleh model.
- `NestedSerializationOptions` mendukung filter rekursif untuk object dan array nested.
- `ActiveModelXmlSerializer` menghasilkan XML dari tipe Serde dengan root, `only`, dan `except`; `skip_types` menghilangkan type marker dan `dasherize` mengganti underscore tag menjadi hyphen. `NestedXmlSerializationOptions` menambahkan nested include serta method values rekursif pada object/array.
- `AttributeParameters::unpermitted(...).permit([...])` menyaring key sebelum `assign_parameters` melakukan mass assignment.
- `cargo run --example mass_assignment_protection` menunjukkan parameter tanpa izin ditolak dan key yang diizinkan berhasil di-assign.

Untuk nested errors, `Errors::import("address", &child_errors)` menyalin error anak dengan prefix dotted seperti `address.street`; `kind` dan message tetap dipertahankan. API ini bersifat eksplisit agar model menentukan relasi mana yang ingin diimpor.

Serialisasi bertingkat hanya memfilter object yang sudah dihasilkan Serde. Rust tidak menyediakan reflection untuk memanggil method dari string, sehingga caller mengirim pasangan nama dan nilai method pada opsi `methods`. `include` mengatur key nested yang sudah ada di hasil Serde; ia tidak memuat relasi secara otomatis. `NestedSerializationOptions` mendukung include rekursif dan array nested.

Contoh gabungan tersedia lewat `cargo run --example nested_serialization`.

`AttributeSet` mendukung JSON, string, integer, float, boolean, date, time, datetime, decimal, binary, serta tipe kustom. Date/time menggunakan `chrono`; decimal memakai `DecimalValue` yang menyimpan teks angka secara eksak; binary direpresentasikan sebagai array byte pada API JSON. Factory default berjalan saat registrasi, bukan secara lazy pada setiap pembacaan. Rust tidak menghasilkan method field dinamis; gunakan nama key. Constraint required/non-null tersedia melalui `register_required`; aturan domain khusus tetap dibuat pada model. Normalizer sebaiknya idempotent karena dapat diterapkan pada setiap assignment dan saat lifecycle validasi.
