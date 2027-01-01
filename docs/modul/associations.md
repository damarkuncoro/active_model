# Modul `associations`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Wrapper typed untuk `belongs_to`, `has_one`, `has_many`, dan index lookup in-memory. |
| Mengapa? | Menyimpan key relasi dengan target model bertipe dan menyelesaikannya lewat data yang diberikan aplikasi. |
| Siapa? | Aplikasi yang menyimpan relasi berbasis identifier dan menyediakan index target. |
| Kapan? | Saat perlu referensi foreign key yang aman dan resolusi eksplisit tanpa ORM. |
| Di mana? | `active_model_rs::associations`. |
| Bagaimana? | Simpan key pada wrapper, masukkan record ke `AssociationIndex`, lalu panggil `resolve`. |

## API inti

- `BelongsTo<T, K>` menyimpan satu optional key menuju target `T`.
- `HasOne<T, K>` adalah alias semantik untuk satu key target.
- `HasMany<T, K>` menyimpan daftar key unik dan mempertahankan urutannya.
- `AssociationIndex<K, T>` memetakan key ke record `T`; caller mengisi dan memelihara index tersebut. Index mendukung insert, lookup immutable/mutable, remove, existence check, dan jumlah record.
- `BelongsTo::is_resolved` dan `HasMany::missing_keys` membantu menemukan foreign key yang tidak punya target dalam index.
- `HasMany::sync_inverse` menjalankan closure pada setiap child yang ditemukan agar aplikasi dapat mengisi foreign key parent di child; key target yang hilang dikembalikan.
- `HasMany::remove_with_inverse` menghapus child key dan menjalankan closure pembersih pada target yang tersedia.
- `BelongsTo`/`HasOne` terserialisasi sebagai object dengan `foreign_key`; `HasMany` sebagai object dengan array `foreign_keys`. Serde menyimpan key, bukan target hasil resolve.

```bash
cargo run --example associations
cargo run --example active_model_relationships
```

Resolusi dilakukan secara eksplisit melalui index in-memory. `sync_inverse` dan `remove_with_inverse` menjalankan closure yang disediakan aplikasi untuk memperbarui inverse field; crate tidak mengetahui struktur foreign key di model. Modul ini tidak melakukan query/lazy loading atau menyimpan perubahan ke database. Lihat [studi kasus relasi antar-model](../studi_kasus/relasi_model.md).
