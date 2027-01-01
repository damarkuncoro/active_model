# Modul `dirty`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | API untuk mengetahui, menerapkan, dan membatalkan perubahan model/atribut. |
| Mengapa? | Memeriksa field yang berubah dan mengelola baseline sebelum/selepas commit aplikasi. |
| Siapa? | Implementor `Dirty` atau pemakai `AttributeSet`. |
| Kapan? | Sebelum menyimpan perubahan, setelah menerapkan perubahan, atau saat rollback. |
| Di mana? | `active_model_rs::dirty` dan method dirty pada `AttributeSet`. |
| Bagaimana? | Bandingkan state saat ini dengan baseline, lalu panggil `changes_applied` atau restore. |

## API inti

- `AttributeTracker<T>` melacak satu nilai.
- `Dirty` mendefinisikan perubahan pada model: `is_changed`, `changed_attributes`, `changes_applied`, dan restore/clear.
- `AttributeSet` melacak dirty state per key dan menyimpan `previous_changes` setelah perubahan diterapkan.

```bash
cargo run --example dirty
cargo run --example attributes
cargo run --example errors_dirty_edge_cases
```

Crate tidak menyimpan perubahan ke database. Lihat [studi kasus dirty tracking](../studi_kasus/dirty_tracking.md).
