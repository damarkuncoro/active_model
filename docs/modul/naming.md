# Modul `naming`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Konvensi nama model dan infleksi untuk element, collection, route, dan partial path. |
| Mengapa? | Menurunkan nama konvensional dari tipe Rust dan mendukung override namespace/inflection. |
| Siapa? | Implementor `ActiveModelName` dan pemakai model naming. |
| Kapan? | Saat butuh nama human, route key, collection, atau parameter model. |
| Di mana? | `active_model_rs::naming`. |
| Bagaimana? | Buat `ModelName` dari nama tipe atau implementasikan `ActiveModelName` untuk nama model tertentu. |

## API inti

- `ModelName` menyimpan `name`, `singular`, `plural`, `element`, `collection`, `param_key`, dan field konvensi lainnya.
- `ModelName::cache_key()` mengembalikan `collection`, mengikuti alias `cache_key` pada Rails.
- `ModelName::to_s()` mengembalikan nama tipe asli yang memenuhi peran `to_s`/`to_str` pada Rails.
- `ActiveModelName::model_name` menghubungkan sebuah tipe dengan `ModelName`.
- Builder `ModelName` mendukung namespace dan inflection eksplisit.
- `Inflections` menyimpan override irregular, uncountable, dan regex plural rules yang dapat dipakai ulang oleh `ModelName::with_inflection_set`; rules dapat dibatasi pada locale dan dipakai melalui `with_locale_inflections`.

```bash
cargo run --example naming
cargo run --example active_model_api_guide
```

Infleksi default mencakup aturan English umum, sejumlah kata tak beraturan, dan kata tak terhitung. `Inflections` menerima aturan khusus per locale melalui `irregular_for_locale`, `uncountable_for_locale`, dan `plural_rule_for_locale`; `add_locale_fallback` menyusun urutan fallback locale. Aplikasi memasok aturan locale yang dibutuhkan. `plural_rule` menerima regex Rust dengan replacement capture group. Lihat [studi kasus model lifecycle](../studi_kasus/model_lifecycle.md).
