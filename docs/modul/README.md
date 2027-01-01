# Dokumentasi per modul

Halaman berikut menjelaskan setiap modul publik `active_model_rs` secara terpisah. Tiap halaman merangkum tujuan, API utama, contoh runnable, batas implementasi, dan hubungan ke modul lain.

Untuk pemetaan seluruh module dan class publik Rails ke API crate ini, lihat [matriks parity Rails Active Model 8.1.4.1](../RAILS_PARITY.md).

| Modul | Fokus | Example utama |
|---|---|---|
| [associations](./associations.md) | Typed foreign-key references dan explicit in-memory lookup | `associations`, `active_model_relationships` |
| [attributes](./attributes.md) | Schema, casting, assignment, unknown-key handlers, generated attribute methods, normalisasi, dirty state per key | `attributes`, `attribute_schema`, `attribute_methods`, `attribute_assignment_handler` |
| [callbacks](./callbacks.md) | Hook lifecycle dan validasi dengan callback | `callbacks`, `lifecycle_callbacks`, `validation_callback_chain` |
| [conversion](./conversion.md) | Model key, parameter, dan partial path | `conversion` |
| [dirty](./dirty.md) | Perubahan nilai model dan atribut | `dirty`, `errors_dirty_edge_cases` |
| [error](./error.md) | Satu error atribut dan detailnya | `errors` |
| [errors](./errors.md) | Koleksi, pencarian, nested import, dan rendering error | `errors`, `errors_dirty_edge_cases` |
| [model](./model.md) | ActiveModel API, builder, factory, dan model composition | `model`, `email_contact`, `active_model_relationships` |
| [naming](./naming.md) | ModelName, infleksi, dan nama route | `naming` |
| [secure_password](./secure_password.md) | Digest BCrypt dan validasi password | `secure_password`, `secure_password_edge_cases` |
| [serialization](./serialization.md) | Serialisasi JSON/XML, filtering, dan nested include | `serialization`, `nested_serialization`, `xml_serialization` |
| [validations](./validations.md) | Validator, rule set, context, validator object, error, dan DSL deklaratif | `validations`, `validation_contexts`, `validation_options`, `validation_methods`, `validation_error`, `attribute_numericality` |
| [lint](./lint.md) | Pemeriksaan runtime untuk kontrak dasar model | `model_lint` |
| [version](./version.md) | Metadata versi crate saat compile time | `version` |
| [translation](./translation.md) | Human name/attribute lookup untuk model | `translation` |

Semua perintah dijalankan dari root package:

```bash
cargo run --example <nama-example>
```
