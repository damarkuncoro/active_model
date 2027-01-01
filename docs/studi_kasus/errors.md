# Studi kasus: menyajikan hasil validasi

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Mengambil error per field dan sebagai pesan lengkap. | Memisahkan proses validasi dari cara aplikasi menampilkan hasilnya. | Layer aplikasi atau UI. | Setelah `Validate::errors`. | `Errors` dan `Error`. | Gunakan `on`, `full_messages`, atau `to_hash` sesuai bentuk yang dibutuhkan. |

## Contoh

```rust
use active_model_rs::Errors;
use serde_json::json;
use std::collections::HashMap;

fn main() {
    let mut errors = Errors::new();
    errors.add("email", "invalid", "is invalid");
    errors.add("base", "blocked", "account is disabled");

    assert_eq!(errors.on("email"), vec!["is invalid"]);
    assert!(errors.added("email", "invalid"));
    assert_eq!(errors.attribute_names(), vec!["base", "email"]);
    assert_eq!(errors.full_messages(), vec!["Email is invalid", "account is disabled"]);
    errors.add_with_options(
        "name",
        "too_short",
        "is too short",
        HashMap::from([(String::from("count"), json!(3))]),
    );
    assert!(errors.to_hash().contains_key("email"));
    assert_eq!(errors.details()["name"][0].options["count"], json!(3));
    errors.delete("email");
    assert!(!errors.added("email", "invalid"));
    errors.add("email", "invalid", "is invalid");
    errors.add("email", "blank", "can't be blank");
    errors.delete_kind("email", "invalid");
    assert!(errors.added("email", "blank"));
    assert_eq!(errors.messages_for("email"), vec!["can't be blank"]);
    assert!(errors.group_by_attribute().contains_key("email"));
}
```

## API utama

- `add` dan `add_raw` menambahkan error.
- `add_with_options` menyimpan metadata error terstruktur; `details` mengelompokkan kind dan opsi per attribute.
- `on` dan `get` mencari error untuk satu attribute.
- `where_kind` dan `added` mencari jenis error tertentu; `attribute_names` memberi daftar field bermasalah.
- `full_messages` dan `full_messages_for` membentuk pesan siap tampil.
- `delete` menghapus error untuk satu attribute dan mengembalikan error yang dihapus.
- `delete_kind` hanya menghapus satu kind pada attribute; kind lain tetap tersimpan. `messages_for` dan `group_by_attribute` menyediakan bentuk pesan yang ringkas.
- `where_options` mencari error memakai attribute, kind opsional, dan subset metadata; `added_with_options` memeriksa kecocokan tersebut, sedangkan `include_attribute` menguji keberadaan error pada field.
- `to_hash` dan `inner` memberi akses ke semua error.
- `clear`, `len`, dan `is_empty` membantu mengelola koleksi.
- `cargo run --example errors_dirty_edge_cases` menunjukkan metadata error dan operasi Dirty per atribut.

Pesan validasi dapat memakai locale melalui `ValidationCatalog` dan `full_messages_in`; nested errors dapat diimpor melalui `Errors::import`.

`errors_struct/mod.rs` menyimpan tipe dan mendaftarkan modul metode. Setiap operasi koleksi error berada pada file sendiri di `src/errors/errors_struct/`; metode publik `Errors` tetap sama.
