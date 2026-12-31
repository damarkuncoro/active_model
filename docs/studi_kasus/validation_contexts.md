# Studi kasus: validasi per context dan kondisi

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Menjalankan aturan validasi pada context atau kondisi tertentu. | Memisahkan aturan create/update dan aturan yang bergantung pada state model sambil tetap menjalankan rule umum pada setiap context. | Implementor model dan pemanggil validasi. | Saat model punya aturan yang berbeda untuk tiap lifecycle. | `ValidationRule`, `ValidationSet`, dan `Validate`. | Daftarkan validator dengan `.on`, `.except_on`, `.when`, atau `.unless`, lalu jalankan lewat `validate_with_context`. |

## Contoh runnable

```bash
cargo run --example validation_contexts
```

## API utama

- `ValidationRule::new` menerima nama attribute dan closure validasi.
- `.on("create")` memilih context tunggal; `.on_any(["create", "update"])` memilih salah satu dari beberapa context.
- `.when` menjalankan rule jika predicate bernilai true.
- `.unless` melewati rule jika predicate bernilai true.
- `.except_on(["context"])` melewati rule untuk context yang dikecualikan.
- `ValidationSet::validate` menjalankan rule umum di seluruh context dan rule khusus hanya di context yang cocok.
- `rules_for` dan `attributes` menginspeksi deklarasi; `remove_attribute` dan `clear` mengubah ruleset yang bisa dimodifikasi.
- `declare_model_validations!` mendeklarasikan daftar rule pada tipe dan mengimplementasikan `Validate` dengan context.
- `ValidationSet::validate_strict` mengembalikan `StrictValidationError` pada rule strict pertama.
- `Validate::errors_with_context` meminta hasil validasi untuk context tertentu.
- `ValidateWithCallbacks::validate_with_callbacks` menjalankan hook dan validation dalam urutan lifecycle.

Rule set tersedia sebagai API runtime atau macro deklaratif. Opsi `allow_blank`, `allow_nil`, strict, dan pesan interpolasi tersedia pada `ValidationRule`; accessor state harus diberikan secara eksplisit karena Rust tidak melakukan refleksi field model.
