# Modul `model`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Trait komposisi model, initializer API, builder generik, dan factory generik. |
| Mengapa? | Memudahkan form object/DTO memakai pola model tanpa mengharuskan persistence. |
| Siapa? | Pemilik struct aplikasi dan pemanggil API model. |
| Kapan? | Saat membuat model dari input map/parameters atau menyusun assignment bernama. |
| Di mana? | `active_model_rs::model`. |
| Bagaimana? | Implementasikan `AttributeAccess + Default`, lalu gunakan `ActiveModelApi`, builder, atau factory. |

## API inti

- `ActiveModel` menggabungkan `ActiveModelName`, `Validate`, `Dirty`, dan `Conversion`.
- `ActiveModelApi` membuat model dari attributes atau permitted parameters.
- `ActiveModelBuilder<M>` membangun satu instance; `ModelFactory<M>` menyimpan baseline reusable.
- `ModelBuildError` membedakan schema/assignment error dari validation errors.
- `declare_active_model!` dapat menghasilkan struct, schema, accessor, typed builder, dan validasi dalam satu deklarasi.

```bash
cargo run --example person_api
cargo run --example model
cargo run --example email_contact
cargo run --example active_model_relationships
cargo run --example active_model_api
cargo run --example active_model_api_edge_cases
```

Lihat [studi kasus ActiveModel API](../studi_kasus/active_model_api.md) dan [ERD konseptual](../ERD.md).
