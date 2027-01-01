# Studi kasus: callback lifecycle

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Menjalankan callback `before`, `around`, dan `after` untuk event model bernama. | Menyisipkan pemeriksaan atau kerja tambahan di sekitar action seperti create/update. | Implementor model dan pemanggil lifecycle. | Saat menjalankan operasi domain yang punya event. | `CallbackChain<T>`. | Daftarkan callback dengan nama event lalu panggil `run`; `false` menghentikan chain. |

## Contoh runnable

```bash
cargo run --example person_callbacks
cargo run --example lifecycle_callbacks
```

Contoh `Person` di [`examples/person_callbacks.rs`](../../examples/person_callbacks.rs) memetakan `define_model_callbacks :create` ke `CallbackChain::run("create", ...)`. Method `create` membungkus aksi model; handler before dapat menghentikan aksi dengan mengembalikan `false`, dan handler after dijalankan saat aksi diteruskan.

Untuk event yang berhasil, urutannya `before`, bagian awal `around`, action, bagian akhir `around`, lalu `after` (urut terbalik untuk beberapa callback `after`). Jika callback `before` mengembalikan `false`, action dan callback berikutnya dilewati. Callback `around` harus memanggil `next` agar chain berlanjut.

Hook `Callbacks` untuk validasi tetap tersedia secara terpisah sebagai `before_validation`, `normalize_attributes`, dan `after_validation`.

Gunakan `validate_with_callbacks(model, context, &chain)` untuk menjalankan hook validasi di dalam event `VALIDATION_EVENT`. Callback event before/around dapat menghentikan action; event after hanya dijalankan setelah action berhasil diteruskan.
