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
- `AttributeTracker::get_mut()` menandai nilai berubah sebelum memberi akses mutable, untuk perubahan in-place seperti modifikasi `Vec`.
- `Dirty` mendefinisikan perubahan pada model: `is_changed`, `changed_attributes`, `changes_applied`, dan restore/clear.
- `AttributeDirty` menambahkan per-model `attribute_change`, `attribute_changed`, `attribute_was`, `attribute_previously_changed`, `attribute_previous_change`, `attribute_previously_was`, `previous_changes`, dan `clear_attribute_change` untuk semua model `AttributeAccess`.
- `AttributeSet` melacak dirty state per key dan menyimpan `previous_changes` setelah perubahan diterapkan.
- `delegate_attribute_set_dirty!(Model, field)` menghasilkan implementasi `Dirty` yang meneruskan semua operasi ke field `AttributeSet` bernama.

```bash
cargo run --example person_dirty
cargo run --example dirty
cargo run --example attributes
cargo run --example errors_dirty_edge_cases
```

Crate tidak menyimpan perubahan ke database. Lihat [studi kasus dirty tracking](../studi_kasus/dirty_tracking.md).
