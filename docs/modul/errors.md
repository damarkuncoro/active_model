# Modul `errors`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Koleksi validation error dengan query, pengelompokan, import nested, dan rendering pesan. |
| Mengapa? | Mengumpulkan seluruh hasil rule dan menyajikannya ke aplikasi/form. |
| Siapa? | Validator menulis error; pemanggil model membaca atau membersihkan koleksi. |
| Kapan? | Sesudah satu atau lebih rule dijalankan. |
| Di mana? | `active_model_rs::errors`; tipe error tunggal ada di `error`. |
| Bagaimana? | Tambahkan/import error, lalu gunakan `on`, `get`, `full_messages`, `to_hash`, atau detail APIs. |

## API inti

- `Errors` menyimpan daftar error, menyediakan `messages()`/`to_hash()` per atribut, `details()`, `len`, `is_empty`, query per atribut/kind, pencocokan opsi subset/ketat, dan clear/delete.
- `where_error(attribute, kind, options)` menggabungkan filter atribut, kind opsional, dan subset detail options dalam satu pencarian; ini padanan Rust untuk `Errors#where`.
- `to_hash_with_full_messages()` mengelompokkan pesan lengkap per atribut, melengkapi `to_hash()` yang hanya mengembalikan pesan tanpa nama atribut.
- `as_json(full_messages)` mengembalikan JSON object dengan pesan biasa atau pesan lengkap, sesuai opsi.
- `to_a()` mengembalikan seluruh pesan lengkap, sama dengan `full_messages()` dan alias Rails `to_a`.
- `iter()` menelusuri error satu per satu dalam urutan penambahan, seperti `Errors#each` Rails.
- `size()` adalah alias `len()` untuk jumlah error tersimpan.
- `added_message(attribute, message)` memeriksa teks pesan persis, melengkapi `added(attribute, kind)` yang mencari kind error.
- `deduplicate()` membuang error identik berulang, mempertahankan urutan pertama, dan mengembalikan jumlah yang dihapus.
- `&Errors`, `&mut Errors`, dan `Errors` mengimplementasikan `IntoIterator`: gunakan iterasi bersama untuk membaca, iterasi mutable untuk mengubah, atau iterasi owned untuk memindahkan setiap `Error` keluar dari koleksi.
- `NestedError` menambahkan prefix path saat membawa error dari objek anak.
- Full message dapat dirender dengan catalog locale atau nama atribut/model khusus.

```bash
cargo run --example errors
cargo run --example errors_dirty_edge_cases
cargo run --example active_model_api_guide
```

Detail operasi ada di [studi kasus errors](../studi_kasus/errors.md).
