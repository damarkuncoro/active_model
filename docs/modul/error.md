# Modul `error`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Representasi satu validation error dan detail terstruktur untuk satu atribut. |
| Mengapa? | Memisahkan key atribut, jenis kegagalan, pesan, dan opsi metadata. |
| Siapa? | Validator dan pemakai hasil validasi. |
| Kapan? | Saat satu rule gagal dan perlu menyimpan pesan atau metadata. |
| Di mana? | `active_model_rs::error`. |
| Bagaimana? | Gunakan `Error` untuk atribut/kind/message/options; gunakan `ErrorDetail` untuk keluaran detail. |

## API inti

- `Error::new` membuat error untuk atribut, kind, dan pesan.
- `detail` mengubah satu error menjadi `ErrorDetail` berisi kind dan options.
- `full_message` menghasilkan pesan dengan nama atribut yang di-humanize.
- `matches` membandingkan subset opsi; `strict_matches` membandingkan opsi persis sambil mengabaikan opsi kontrol validasi.
- `ErrorDetail` menyediakan representasi detail yang dapat diekspor.

```bash
cargo run --example errors
cargo run --example errors_dirty_edge_cases
```

Untuk kumpulan error dan operasi query lihat [modul errors](./errors.md).
