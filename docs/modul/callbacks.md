# Modul `callbacks`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Kontrak hook dan chain callback untuk lifecycle yang dipanggil aplikasi. |
| Mengapa? | Menjalankan persiapan, normalisasi, atau aksi setelah validasi secara berurutan. |
| Siapa? | Model yang mengimplementasikan `Callbacks`; pemanggil tetap mengendalikan lifecycle. |
| Kapan? | Sebelum/setelah validasi atau saat menyusun callback event chain. |
| Di mana? | `active_model_rs::callbacks`; integrasi validasi ada di `validations`. |
| Bagaimana? | Implementasikan hook, lalu panggil `validate_with_callbacks` atau `CallbackChain`. |

## API inti

- `Callbacks`: `before_validation`, `normalize_attributes`, dan `after_validation`.
- `CallbackChain`: menyusun handler berurutan dan mendukung abort.
- `ValidateWithCallbacks`: menjalankan before hook, normalisasi, validasi context, lalu after hook.

```bash
cargo run --example callbacks
cargo run --example lifecycle_callbacks
cargo run --example attribute_schema
```

Hook tidak dipanggil otomatis oleh crate; aplikasi menentukan kapan lifecycle berjalan. Detail ada di [studi kasus callbacks](../studi_kasus/callbacks.md).
