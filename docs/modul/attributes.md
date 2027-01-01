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
- `declare_model_attributes!` menghasilkan schema/accessor; `declare_active_model!` juga menghasilkan model, typed builder, dan validasi.
- `normalize_with`, `inherit_schema`, `validate_schema`, `origin_for`, dan perubahan per key melengkapi lifecycle atribut.
- `read_required_attribute` dan `AttributeSet::require_attribute` mengembalikan `MissingAttributeError` jika key tidak memiliki nilai. Overflow angka integer saat casting dilaporkan sebagai `AttributeError::OutOfRange(RangeError)`.
- Batas integer bisa ditentukan dengan `AttributeKind::integer_with_limit(4)` untuk signed 32-bit, sampai 8 byte. `AttributeKind::Integer` tetap memakai signed 64-bit agar model yang sudah ada tidak berubah perilakunya.

## Contoh

```bash
cargo run --example attributes
cargo run --example attribute_assignment
cargo run --example attribute_schema
cargo run --example attribute_accessors
cargo run --example mass_assignment_protection
```

Lihat [studi kasus attributes dan serialization](../studi_kasus/attributes_serialization.md). `AttributeSet` bukan database record dan tidak melakukan persistence.
