# Studi kasus per modul

Contoh berikut menunjukkan cara menyusun API `active_model_rs` dalam alur aplikasi kecil. Tiap halaman mencantumkan konteks 5W1H, API terkait, dan contoh yang dapat dipindahkan ke aplikasi.

Contoh runnable Cargo tersedia per fitur di `examples/`: termasuk `attribute_accessors`, `attribute_aliases`, `mass_assignment_protection`, `secure_password_edge_cases`, `errors_dirty_edge_cases`, `active_model_api_edge_cases`, `active_model_api_guide`, serialisasi nested rekursif, serta `xml_serialization`. `attribute_accessors` menunjukkan deklarasi schema plus accessor dalam satu macro. Contoh schema turunan juga tersedia di [`attribute_schema.rs`](../../examples/attribute_schema.rs), sedangkan typed assignment dasar ada di [`attributes.rs`](../../examples/attributes.rs).

- [Validasi model](./validasi_model.md)
- [Method validation Rails ke Rust](./validation_methods.md)
- [Validasi berdasarkan context dan kondisi](./validation_contexts.md)
- [Opsi validasi dan declaration DSL](./validation_options.md)
- [Parity test Rust dan Ruby ActiveModel](./validation_parity.md)
- [Acceptance dan comparison](./acceptance_comparison.md)
- [Mengumpulkan dan menampilkan error](./errors.md)
- [Melacak perubahan atribut](./dirty_tracking.md)
- [Menyusun model, identitas, dan lifecycle](./model_lifecycle.md)
- [Callback lifecycle](./callbacks.md)
- [AttributeSet dan serialisasi JSON](./attributes_serialization.md)
- [SecurePassword](./secure_password.md)
- [ActiveModel API](./active_model_api.md)
- [Relasi antar-model](./relasi_model.md)
