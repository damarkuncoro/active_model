# Modul `attributes`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Penyimpanan atribut bernama dengan schema, casting, default, normalisasi, asal nilai, dan dirty tracking. |
| Mengapa? | Menjaga assignment dinamis tetap konsisten dengan tipe dan aturan schema model. |
| Siapa? | Implementor model dan pemakai `AttributeSet`. |
| Kapan? | Saat menerima input form/JSON atau membaca perubahan per field. |
| Di mana? | `active_model_rs::attributes`. |
| Bagaimana? | Daftarkan key, lalu gunakan `assign` atau `assign_attributes`; hubungkan model melalui `AttributeAccess`. |

## API inti

- `AttributeSet` dan `AttributeDefinition` menyimpan state serta schema atribut.
- `AttributeKind`, `AttributeType`, `AttributeValue`, dan `AttributeTypeRegistry` menangani tipe bawaan dan kustom.
- `AttributeParameters` dan `assign_parameters` melindungi mass assignment sampai key diizinkan.
- `assign_attributes_with_handler` mempertahankan assignment schema dan meneruskan key tak dikenal ke closure yang disediakan aplikasi, sebagai padanan eksplisit `attribute_writer_missing`.
- `declare_model_attributes!` menghasilkan schema/accessor; `declare_active_model!` juga menghasilkan model, typed builder, dan validasi.
- `normalize_with`, `inherit_schema`, `validate_schema`, `origin_for`, dan perubahan per key melengkapi lifecycle atribut.
- `read_required_attribute` dan `AttributeSet::require_attribute` mengembalikan `MissingAttributeError` jika key tidak memiliki nilai. Overflow angka integer saat casting dilaporkan sebagai `AttributeError::OutOfRange(RangeError)`.
- `attribute_before_type_cast` dan `attributes_before_type_cast` menyimpan nilai input mentah di samping nilai hasil casting. Baseline raw input ikut diperbarui saat `changes_applied` dan dipulihkan oleh `restore_attributes`.
- `AttributeKind::Integer` memakai limit signed 32-bit (4 byte), mengikuti default Rails. Gunakan `AttributeKind::integer_with_limit(8)` jika model membutuhkan signed 64-bit; lebar 1–8 byte didukung.
- `DateTime` menerima RFC3339 dengan timezone dan ISO datetime tanpa offset; input tanpa offset ditafsirkan sebagai UTC lalu dinormalisasi ke RFC3339 UTC.
- `AttributeMethods` menyediakan `has_attribute`, `attribute_present`, dan `clear_attribute`. Macro `declare_attribute_methods!` menghasilkan method statis per atribut seperti `clear_name`, `name_present`, dan `has_name`.

## Contoh

```bash
cargo run --example attributes
cargo run --example attribute_assignment
cargo run --example attribute_assignment_handler
cargo run --example attribute_schema
cargo run --example attribute_accessors
cargo run --example attribute_methods
cargo run --example mass_assignment_protection
```

Lihat [studi kasus attributes dan serialization](../studi_kasus/attributes_serialization.md). `AttributeSet` bukan database record dan tidak melakukan persistence.
