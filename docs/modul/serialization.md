# Modul `serialization`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Helper serialisasi JSON/XML dengan filter field, root, nested include, dan method values. |
| Mengapa? | Menghasilkan payload model terkontrol untuk API tanpa membuat serializer Rails dependency. |
| Siapa? | Tipe Serde `Serialize` dan pemanggil serializer XML. |
| Kapan? | Saat mengubah model menjadi JSON/XML untuk output atau respons. |
| Di mana? | `active_model_rs::serialization`. |
| Bagaimana? | Pakai `ActiveModelSerializer` untuk JSON atau `ActiveModelXmlSerializer` untuk XML; atur options filter/include. |

## API inti

- `SerializationOptions`: top-level `only` dan `except`.
- `ExtendedSerializationOptions`: field filter, nested include, dan method values.
- `NestedSerializationOptions`: filter recursive untuk nested object dan arrays.
- XML memakai `XmlSerializationOptions` dan `NestedXmlSerializationOptions`.

```bash
cargo run --example serialization
cargo run --example active_model_relationships
cargo run --example nested_serialization
cargo run --example xml_serialization
```

Serializer hanya membentuk output; ia tidak memuat association dari database. Lihat [ERD konseptual](../ERD.md) untuk relasi runtime.
