# Studi kasus: validasi model pengguna

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Memvalidasi username dan umur sebelum dipakai aplikasi. | Menjaga aturan domain dekat dengan model dan mengumpulkan semua kegagalan dalam satu `Errors`. | Implementor model dan pemanggil model. | Saat menerima input atau sebelum menyimpan perubahan. | `validations` dan implementasi `Validate` milik aplikasi. | Implementasikan `Validate`, lalu panggil fungsi validator dengan attribute dan `&mut Errors`. |

## Contoh

```rust
use active_model_rs::prelude::*;
use active_model_rs::validations;

struct User {
    username: String,
    age: u32,
}

impl Validate for User {
    fn validate(&self, errors: &mut Errors) {
        validations::presence::validate_presence("username", &self.username, errors, None);
        validations::length::validate_length(
            "username", &self.username, Some(3), Some(30), None, errors, None,
        );
        validations::numericality::validate_numericality(
            "age", self.age, None, Some(18), None, Some(120), None, errors, None,
        );
    }
}

fn main() {
    let user = User { username: "al".into(), age: 16 };
    assert!(!user.is_valid());
    assert_eq!(user.errors().len(), 3);
}
```

## API utama

- `Validate::validate` untuk mendefinisikan aturan model.
- `is_valid` untuk pemeriksaan boolean.
- `errors` untuk membaca semua hasil validasi.
- `validations::presence`, `validations::length`, dan `validations::numericality` untuk aturan field.

Modul `presence` menjadi facade untuk trait `IsPresent` dan validator. Implementasi tiap tipe berada dalam file sendiri di `src/validations/presence/`; macro integer dipakai bersama agar aturan numerik tidak diduplikasi.

## Referensi kode

- Implementasi validator: `src/validations/`
- Penggunaan dalam package: `tests/model_test.rs`
