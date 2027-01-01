# Modul `secure_password`

## 5W1H

| Pertanyaan | Jawaban |
|---|---|
| Apa? | Helper password berbasis BCrypt untuk digest dan autentikasi. |
| Mengapa? | Menyimpan digest password dan memeriksa password tanpa menyimpan plaintext sebagai digest. |
| Siapa? | Aplikasi yang menyediakan penyimpanan digest melalui modelnya. |
| Kapan? | Saat membuat digest, authenticate, confirmation, challenge, atau validasi panjang password. |
| Di mana? | `active_model_rs::secure_password`. |
| Bagaimana? | Buat `SecurePassword`, set password, ambil digest, dan validasi input terhadap digest yang tersimpan. |

## API inti

- `SecurePassword` mengelola password, confirmation, challenge, cost, dan digest sementara.
- `SecurePasswordAccess` dan `declare_secure_password!` menghubungkan field state pada model ke assignment password, digest, autentikasi, confirmation, challenge, dan validasi.
- Aplikasi bertanggung jawab menyimpan hasil `digest()` pada record/datastore-nya.
- Validasi dapat membatasi panjang dan memeriksa confirmation/challenge sesuai state yang disediakan.

```bash
cargo run --example secure_password
cargo run --example secure_password_edge_cases
```

Model tetap menyimpan `password_digest` ke datastore aplikasi setelah mengambil `password_digest()`. Modul ini tidak menyediakan persistence atau reset-token ActiveRecord. Lihat [studi kasus SecurePassword](../studi_kasus/secure_password.md).
