# Modul `conversion`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Trait untuk representasi model, key, URL parameter, dan partial path. |
| Mengapa? | Menyediakan konvensi model tanpa mengikat struct pada ORM. |
| Siapa? | Implementor model dan pemakai nilai model untuk routing/URL. |
| Kapan? | Saat model perlu `to_model`, `to_key`, `to_param`, atau partial path. |
| Di mana? | `active_model_rs::conversion`. |
| Bagaimana? | Implementasikan `to_key`; atur `is_persisted` bila `to_param` boleh dibuat. |

## API inti

- `Conversion::to_model` mengembalikan referensi model itu sendiri.
- `to_key` disediakan implementor; `to_param` memakai key hanya saat persisted.
- `param_delimiter` mengatur delimiter key; default-nya `-`.
- `to_partial_path` memakai `ActiveModelName`; `to_partial_path_for` menerima nama eksplisit.

```bash
cargo run --example conversion
```

Trait ini tidak menyimpan record dan tidak membuat route web. Naming terkait dijelaskan di [modul naming](./naming.md).
