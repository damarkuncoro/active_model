# Studi kasus: relasi antar-model

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Menyusun `Directory` dengan banyak `Account`, dan tiap account memiliki satu `Address`. | Memvalidasi objek bertingkat dan mempertahankan path error sampai parent. | Implementor struct model aplikasi. | Saat form/API menerima aggregate input atau payload nested. | `examples/active_model_relationships.rs`, `Validate`, `Errors::import`, dan `ActiveModelSerializer`. | Simpan child sebagai field bertipe Rust, panggil validasi child dari parent, prefix error dengan key/index, dan serialize nested struct lewat Serde. |

## Jalankan example

```bash
cargo run --example active_model_relationships
```

Example composition berisi relasi in-memory berikut:

```text
Directory
└── accounts: Vec<Account>
    └── address: Address
```

`Account` memvalidasi `Address` dan mengimpor error dengan prefix `address`. `Directory` memvalidasi setiap account dan menambahkan index pada path error, misalnya `accounts.0.address.city`. `ActiveModelSerializer` menghasilkan JSON nested dari struct Serde.

Wrapper foreign key generik tersedia di modul `associations`: `BelongsTo<T, K>`, `HasOne<T, K>`, `HasMany<T, K>`, dan `AssociationIndex<K, T>`. Jalankan `cargo run --example associations` untuk melihat key resolution, dedup key `has_many`, target yang tidak ditemukan, sinkronisasi/pembersihan inverse field melalui closure, serta Serde round-trip yang hanya membawa foreign key.

## Batas implementasi

Composition memakai field struct bertipe; wrappers `associations` menambahkan key references dan lookup index eksplisit. `sync_inverse`/`remove_with_inverse` hanya memanggil closure aplikasi pada child yang ditemukan; keduanya tidak menyinkronkan transaksi. Crate tidak menyediakan lazy loading, identity map, atau persistence. Untuk JSON nested, filter serialisasi lebih lanjut ada di [`nested_serialization.rs`](../../examples/nested_serialization.rs). Diagram relasi runtime ada di [ERD konseptual](../ERD.md).
