# Studi kasus per modul

Contoh berikut menunjukkan cara menyusun API `active_model_rs` dalam alur aplikasi kecil. Tiap halaman mencantumkan konteks 5W1H, API terkait, dan contoh yang dapat dipindahkan ke aplikasi.

Contoh runnable Cargo ada di [`examples/attributes.rs`](../../examples/attributes.rs) untuk typed assignment, normalisasi, dan dirty tracking; serta [`examples/attribute_schema.rs`](../../examples/attribute_schema.rs) untuk akses atribut pada model, default factory, asal nilai, schema turunan, dan normalisasi saat validasi.

- [Validasi model](./validasi_model.md)
- [Validasi berdasarkan context dan kondisi](./validation_contexts.md)
- [Opsi validasi dan declaration DSL](./validation_options.md)
- [Parity test Rust dan Ruby ActiveModel](./validation_parity.md)
- [Acceptance dan comparison](./acceptance_comparison.md)
- [Mengumpulkan dan menampilkan error](./errors.md)
- [Melacak perubahan atribut](./dirty_tracking.md)
- [Menyusun model, identitas, dan lifecycle](./model_lifecycle.md)
- [AttributeSet dan serialisasi JSON](./attributes_serialization.md)
- [SecurePassword](./secure_password.md)
- [ActiveModel API](./active_model_api.md)
