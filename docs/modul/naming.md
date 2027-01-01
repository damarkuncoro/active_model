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
- `ActiveModelName::model_name` menghubungkan sebuah tipe dengan `ModelName`.
- Builder `ModelName` mendukung namespace dan inflection eksplisit.

```bash
cargo run --example naming
cargo run --example active_model_api_guide
```

Infleksi default mencakup aturan English umum, sejumlah kata tak beraturan, dan kata tak terhitung. Gunakan `with_inflections` untuk aturan domain khusus. Pluralisasi seluruh locale dan seluruh database aturan Active Support belum dicakup. Lihat [studi kasus model lifecycle](../studi_kasus/model_lifecycle.md).
