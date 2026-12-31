# Studi kasus: persetujuan checkbox dan batas umur

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Memeriksa persetujuan syarat dan membandingkan nilai numerik dengan batas. | Menyatakan aturan penerimaan dan hubungan antar nilai secara eksplisit. | Implementor `Validate`. | Saat memvalidasi checkbox atau aturan seperti umur minimum. | `validations::acceptance` dan `validations::comparison`. | Gunakan helper checkbox default atau berikan nilai yang diterima; gunakan `ComparisonOptions` untuk perbandingan. |

## Contoh

```rust
use active_model_rs::{
    AcceptanceValue, ComparisonOptions, Errors, validate_checkbox_acceptance,
    validate_comparison, validate_acceptance,
};

fn main() {
    let mut errors = Errors::new();

    let terms_accepted = false;
    validate_checkbox_acceptance("terms", Some(&terms_accepted), &mut errors, None);

    let allowed = [
        AcceptanceValue::String("yes".to_owned()),
        AcceptanceValue::Bool(true),
    ];
    let confirmed = String::from("no");
    validate_acceptance("policy", Some(&confirmed), &allowed, false, &mut errors, None);

    let minimum_age = 18;
    validate_comparison(
        "age",
        &16,
        ComparisonOptions {
            greater_than_or_equal_to: Some(&minimum_age),
            ..Default::default()
        },
        &mut errors,
        None,
    );

    assert_eq!(errors.len(), 3);
}
```

## API utama

- `validate_checkbox_acceptance`: nilai default yang diterima adalah `true` dan `"1"`; `None` dilewati.
- `validate_acceptance`: menerima slice `AcceptanceValue` dan opsi `allow_nil`.
- `validate_comparison`: mendukung `greater_than`, `greater_than_or_equal_to`, `equal_to`, `less_than`, `less_than_or_equal_to`, dan `other_than`.
- `validate_comparison_with_model` dengan `DynamicComparisonOptions` menghitung target dari model saat validasi.

Tipe nilai acceptance dan kontrak model tetap dideklarasikan di facade `acceptance.rs`. Setiap accessor virtual dan fungsi validator disimpan dalam modul masing-masing di `src/validations/acceptance/`; helper nilai default `true`/`"1"` dipakai bersama.
