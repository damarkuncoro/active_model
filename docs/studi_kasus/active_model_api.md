# Studi kasus: ActiveModel API

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Membuat model dari map atribut dan membaca subset field berdasarkan nama. | Menyamakan pola inisialisasi hash dan akses atribut yang umum pada ActiveModel. | Implementor struct model. | Saat membangun form object, DTO, atau model tanpa database. | Trait `ActiveModelApi`, `AttributeAccess`, `SliceAttributes`, dan `ValuesAt`. | Implementasikan `AttributeAccess`, sediakan `Default`, lalu panggil `from_attributes` dengan map opsional. |

## Contoh runnable

```bash
cargo run --example active_model_api
cargo run --example active_model_api_edge_cases
```

`ActiveModelApi::from_attributes(None)` mengembalikan model default. Jika map diberikan, semua key di-assign lewat `AttributeAccess::assign_attributes`; model yang memakai `AttributeSet` mendapatkan casting dan assignment atomik dari schema.

`slice_attributes` menghasilkan map owned yang hanya berisi key yang ada. `values_at` mempertahankan urutan permintaan dan memberi `None` untuk key yang tidak ada. Ini padanan eksplisit Rust untuk `ActiveModel::Access`; Rust tidak memanggil method field secara dinamis.

`declare_attribute_accessors!` dapat membuat method getter/setter bertipe saat compile time; contohnya ada di `cargo run --example attribute_accessors`.

Contoh edge case menunjukkan inisialisasi tanpa parameter, key yang hilang, dan kegagalan assignment untuk key di luar schema.
