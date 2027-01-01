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
- `before_if(event, condition, callback)`: menjalankan callback sebelum event hanya jika predicate cocok; kondisi false membiarkan chain berlanjut.
- `before_unless(event, condition, callback)`: menjalankan callback sebelum event hanya jika predicate tidak cocok.
- `after_if(event, condition, callback)`: menjalankan callback setelah action hanya jika predicate cocok.
- `around_if(event, condition, callback)`: membungkus callback berikutnya hanya jika predicate cocok; jika tidak cocok, meneruskan chain langsung.
- `around_unless` dan `after_unless` menjalankan callback hanya ketika predicate bernilai false.
- `prepend_before(event, callback)` menyisipkan handler di posisi pertama callback before pada event.
- `ValidateWithCallbacks`: menjalankan before hook, normalisasi, validasi context, lalu after hook.
- `validate_with_callbacks(model, context, chain)`: membungkus lifecycle validasi di dalam `CallbackChain` bernama `VALIDATION_EVENT`; callback before/around dapat membatalkan event dan callback after berjalan setelah action selesai.

```bash
cargo run --example callbacks
cargo run --example person_callbacks
cargo run --example lifecycle_callbacks
cargo run --example validation_callback_chain
cargo run --example attribute_schema
```

Pemanggil tetap menentukan kapan lifecycle dijalankan; helper tersebut menghubungkan seluruh callback event dengan hook validasi dalam satu pemanggilan. Detail ada di [studi kasus callbacks](../studi_kasus/callbacks.md).
