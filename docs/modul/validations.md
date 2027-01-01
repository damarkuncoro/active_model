# Modul `validations`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Validator per nilai dan kontrak/rule set untuk validasi model. |
| Mengapa? | Menjaga aturan domain konsisten dan mengumpulkan error yang dapat ditampilkan. |
| Siapa? | Implementor `Validate`, `ValidationSet`, atau deklarasi macro model. |
| Kapan? | Sebelum menerima input, mengirim form, atau menjalankan aksi aplikasi. |
| Di mana? | `active_model_rs::validations`. |
| Bagaimana? | Implementasikan `validate`, susun `ValidationRule`, atau pakai `declare_model_validations!`/`declare_active_model!`. |

## API inti

- Validator: presence, absence, acceptance, length, numericality, format, inclusion/exclusion, confirmation, dan comparison.
- `ValidationSet<M>` dan `ValidationRule<M>` mendukung context, conditions, strict mode, message interpolation, dan value state.
- `ModelValidator<T>` dan `ValidationRule::with_validator` menyediakan reusable validator object; `ValidationSet::add_each` menjalankan logic per atribut.
- `validate_attribute_numericality` membaca input mentah dari `AttributeSet` bila tersedia, meng-cast numeric string, lalu menerapkan batas/aturan numericality.
- `ValidationCatalog` menyimpan pesan/nama model/atribut berbasis locale. `add_fallback` mengatur urutan fallback locale untuk lookup pesan dan nama terjemahan; helper kelas-level model ada di modul [`translation`](./translation.md).
- `ValidateWithCallbacks` menggabungkan validasi dengan callback dan normalisasi.
- `validate_or_error(&model)` mengikuti pola `validate!`: sukses untuk model valid, atau mengembalikan `ValidationError` yang membawa seluruh `Errors`.
- `validate_or_error_with_context(&model, Some("create"))` menjalankan validasi dalam context yang dipilih dan mengembalikan error bertipe bila gagal.
- `ValidationState::is_invalid` dan `is_invalid_with_context` menyediakan pasangan method Rails `invalid?` untuk validasi biasa dan berbasis context.

```bash
cargo run --example validations
cargo run --example validation_contexts
cargo run --example validation_options
cargo run --example validation_dsl
cargo run --example validation_methods
cargo run --example validation_error
cargo run --example attribute_numericality
scripts/validation_parity.sh
```

Pemetaan method Rails ke Rust ada di [studi kasus validation methods](../studi_kasus/validation_methods.md). Parity runner membandingkan cakupan kasus yang didefinisikan di repository, bukan seluruh Rails. Lihat juga [studi kasus validasi](../studi_kasus/validasi_model.md).
