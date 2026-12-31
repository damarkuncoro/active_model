# Studi kasus: SecurePassword

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Menyimpan dan memeriksa password memakai BCrypt. | Password mentah tidak disimpan sebagai credential; digest dapat diverifikasi dengan aman. | Model aplikasi yang menyimpan akun. | Saat membuat password, autentikasi, atau memperbarui credential dengan challenge. | `SecurePassword` dan model yang menyimpan `digest()`. | Buat state password, panggil `set_password`, persist digest, lalu validasi dengan error collection. |

## Contoh runnable

```bash
cargo run --example secure_password
cargo run --example secure_password_edge_cases
```

```rust
let mut password = SecurePassword::with_cost(4);
password.set_password(Some("sandi-rahasia"))?;
let digest_for_storage = password.digest().unwrap();
assert!(password.authenticate("sandi-rahasia"));
```

## API utama

- `set_password(Some(value))` membuat BCrypt digest; `None` menghapus password dan digest; nilai kosong mempertahankan nilai sebelumnya, mengikuti setter Rails.
- `digest` mengembalikan string digest yang harus disimpan oleh model aplikasi.
- `authenticate` memeriksa kandidat password dan mengembalikan `bool`.
- `set_confirmation` dan `set_challenge` mengatur input virtual untuk validasi.
- `validate(attribute, digest_was, errors)` memeriksa digest wajib, challenge terhadap digest sebelumnya, konfirmasi, dan batas 72 byte BCrypt.
- `with_cost` mengatur cost BCrypt. Default mengikuti `bcrypt::DEFAULT_COST`; ukur cost yang sesuai lingkungan sebelum produksi.
- `salt` mengembalikan prefix salt BCrypt dari digest.
- Contoh edge case memverifikasi konfirmasi/challenge yang salah, password lebih dari 72 byte, nilai kosong yang mempertahankan state, dan `None` yang membersihkan digest.

`SecurePassword` berdiri sendiri dan tidak membuat method dinamis atau menyimpan database. Model bertanggung jawab memindahkan digest ke field persisted dan memberikan digest sebelum perubahan ke `validate` untuk challenge. Reset token Rails membutuhkan mekanisme token dan expiry dari ActiveRecord, sehingga belum disediakan di crate ini.
