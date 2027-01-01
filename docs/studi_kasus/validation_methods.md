# Studi kasus: method validation Rails ke Rust

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Memetakan `validate`, `validates`, `validates!`, `validates_with`, dan `validates_each` ke API Rust. | Memperjelas padanan method Rails sekaligus perbedaan error handling Rust. | Implementor model dan validator reusable. | Saat menulis custom validation, DSL, strict rules, atau rule per atribut. | `Validate`, `ValidationRule`, `ValidationSet`, `ModelValidator`, dan declaration macros. | Gunakan trait/method untuk validasi model, macro/rule set untuk deklarasi, `validate_strict` untuk `Result`, validator object untuk logic reusable, dan `add_each` untuk beberapa atribut. |

## Pemetaan API

| Rails | Rust | Perilaku |
|---|---|---|
| `validate :method` / block | Implementasikan `Validate::validate`, biasanya dengan private helper | Tambahkan error langsung ke `Errors`. |
| `validates :attribute, ...` | `declare_active_model!`, `declare_model_validations!`, atau `ValidationRule` | Macro DSL menutup aturan presence/absence umum; `ValidationSet` menyusun aturan dan opsi lain. |
| `validates!` / `strict: true` | `ValidationRule::strict(true)` dan `ValidationSet::validate_strict` | Mengembalikan `Result<(), StrictValidationError>` pada strict failure; tidak melempar exception. Error tetap ditambahkan ke `Errors`. |
| `validates_with ValidatorClass` | `ModelValidator<T>` dan `ValidationRule::with_validator` | Menggunakan validator object reusable; closure validator juga didukung. |
| `validates_each :a, :b` | `ValidationSet::add_each` atau `validation_each` | Memanggil callback satu kali untuk tiap nama atribut. |

## Jalankan example

```bash
cargo run --example validation_methods
cargo run --example validation_contexts
cargo run --example validation_dsl
```

Contoh lengkap berada di [`validation_methods.rs`](../../examples/validation_methods.rs). Strict validation menggunakan error typed karena Rust tidak memakai exception untuk alur `Result` ini.
