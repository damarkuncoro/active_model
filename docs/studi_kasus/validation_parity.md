# Studi kasus: parity test Rust dan Ruby ActiveModel

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Menjalankan kasus validasi yang sama di Rust dan Ruby ActiveModel lalu membandingkan attribute serta error kind. | Menemukan perbedaan perilaku yang tidak terlihat dari pemeriksaan compile saja. | Kontributor `active_model_rs`. | Saat mengubah validator atau menyelaraskan API dengan Rails. | `examples/validation_parity.rs`, `tools/validation_parity.rb`, dan `scripts/validation_parity.sh`. | Runner mengumpulkan error dari kedua bahasa, menormalkan hasil JSON, lalu membandingkannya. |

## Cara menjalankan

```bash
scripts/validation_parity.sh
```

Harness membandingkan 41 skenario: presence, absence, acceptance, format, inclusion/exclusion, length, numericality, comparison, confirmation, batas numerik, rentang, konversi string, `allow_nil`/`allow_blank`, pesan khusus, context `publish`, kondisi `when`/`unless` termasuk skip, strict validation, serta target comparison dan numericality dinamis. Runner membandingkan attribute, error kind, dan pesan agar perbedaan pesan bawaan maupun khusus terdeteksi.

Ruby **3.4.13** tersedia secara lokal di `target/ruby-3.4.13/bin/ruby`, bersama ActiveSupport **8.1.4.1** yang dipasang ke gem directory runtime tersebut. Jalankan parity dengan source referensi ActiveModel Rails 8.1.4.1:

```bash
RUBY_BIN="$PWD/target/ruby-3.4.13/bin/ruby" \
ACTIVE_MODEL_REFERENCE_LIB="$PWD/docs/referensi/activemodel/lib" \
scripts/validation_parity.sh
```

Runner default tetap menggunakan ActiveModel gem dari Ruby environment aktif. Hasil pengecekan dengan runtime lokal: **Validation parity matched (ActiveModel 8.1.4.1, Ruby 3.4.13)**.
