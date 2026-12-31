# Studi kasus: menyajikan hasil validasi

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Mengambil error per field dan sebagai pesan lengkap. | Memisahkan proses validasi dari cara aplikasi menampilkan hasilnya. | Layer aplikasi atau UI. | Setelah `Validate::errors`. | `Errors` dan `Error`. | Gunakan `on`, `full_messages`, atau `to_hash` sesuai bentuk yang dibutuhkan. |

## Contoh

```rust
use active_model_rs::Errors;

fn main() {
    let mut errors = Errors::new();
    errors.add("email", "invalid", "is invalid");
    errors.add("base", "blocked", "account is disabled");

    assert_eq!(errors.on("email"), vec!["is invalid"]);
    assert!(errors.added("email", "invalid"));
    assert_eq!(errors.attribute_names(), vec!["base", "email"]);
    assert_eq!(errors.full_messages(), vec!["Email is invalid", "account is disabled"]);
    assert!(errors.to_hash().contains_key("email"));
    errors.delete("email");
    assert!(!errors.added("email", "invalid"));
}
```

## API utama

- `add` dan `add_raw` menambahkan error.
- `on` dan `get` mencari error untuk satu attribute.
- `where_kind` dan `added` mencari jenis error tertentu; `attribute_names` memberi daftar field bermasalah.
- `full_messages` dan `full_messages_for` membentuk pesan siap tampil.
- `delete` menghapus error untuk satu attribute dan mengembalikan error yang dihapus.
- `to_hash` dan `inner` memberi akses ke semua error.
- `clear`, `len`, dan `is_empty` membantu mengelola koleksi.

Saat ini pesan dibentuk langsung oleh crate; integrasi locale/I18n dan nested errors belum tersedia.

`errors_struct.rs` menyimpan tipe dan mendaftarkan modul metode. Setiap operasi koleksi error berada pada file sendiri di `src/errors/errors_struct/`; metode publik `Errors` tetap sama.
