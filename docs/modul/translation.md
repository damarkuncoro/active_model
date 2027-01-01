# Modul `translation`

`Translation` menyediakan helper kelas-level untuk model yang mengimplementasikan `ActiveModelName`. Ia memakai `ModelName::i18n_key` dan `ValidationCatalog` yang diberikan aplikasi.

```rust
let display_name = Translation::human_name::<EmailContact>("id-ID", &catalog);
let field_name =
    Translation::human_attribute_name::<EmailContact>("id-ID", "email", &catalog);
let scope = Translation::i18n_scope::<EmailContact>();
let ancestors = Translation::lookup_ancestors::<EmailContact>();
```

Nama model dan atribut mengikuti locale serta fallback yang dikonfigurasi pada catalog. `lookup_ancestors` saat ini mengembalikan model itu sendiri karena crate tidak memiliki pewarisan class seperti Ruby.

Jalankan contoh dengan `cargo run --example translation`.
