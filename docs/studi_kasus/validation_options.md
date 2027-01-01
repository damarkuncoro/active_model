# Studi kasus: opsi validasi dan deklarasi rule

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Menggunakan opsi umum untuk rule, target comparison dinamis, parsing input numerik, dan field acceptance virtual. | Mengurangi logika berulang di model dan menyimpan deklarasi rule dekat tipe model. | Implementor model dan pemanggil validasi. | Saat aturan menerima nilai opsional, bergantung pada state model, atau butuh strict failure. | `ValidationRule`, `ValidationSet`, `DynamicComparisonOptions`, dan acceptance helpers. | Gunakan `declare_model_validations!`, accessor state untuk allow nil/blank, serta `validate_strict` untuk menerima error strict bertipe. |

## Contoh runnable

```bash
cargo run --example validation_options
cargo run --example validation_dsl
```

`validation_dsl` menunjukkan shorthand `presence` dan `absence` pada `declare_model_validations!` untuk model yang memiliki `AttributeAccess`.

## API utama

- `ValidationRule::allow_nil` dan `allow_blank` melewati rule jika accessor yang dipasang dengan `with_value_state` mengembalikan state yang sesuai. Rule biasa tanpa accessor tidak dapat menebak nilai field dari model.
- Untuk model yang mengimplementasikan `AttributeAccess`, `ValidationRule::with_registered_attribute` membaca nilai dan status nil/blank dari key `AttributeSet` secara otomatis.
- `ValidationRule::message` mendukung `%{attribute}`, `%{translated_attribute_name}`, `%{value}`, `%{count}`, dan token tambahan yang diberikan lewat `.interpolate(name, value)`; `%{value}` menggunakan formatter dari accessor state.
- `ValidationRule::with_catalog(locale, catalog)` menerapkan fallback pesan berdasarkan locale dan `kind` error. `ValidationCatalog::with_builtin_messages()` menyediakan template bahasa Inggris dan Indonesia; attribute name dapat diterjemahkan dengan `insert_attribute_name`. Pesan eksplisit dari `.message(...)` tetap diprioritaskan.
- `ValidationRule::with_model_key` mengaktifkan pesan khusus attribute/model dari katalog; fallback berjalan dari pesan attribute, pesan model, lalu pesan locale umum.
- `Errors::full_messages_in` dan `full_messages_for_in` menggunakan nama atribut dari `ValidationCatalog`, lalu kembali ke humanize bawaan jika terjemahan tidak tersedia.
- `ValidationCatalog::insert_model_attribute_name` dan `Errors::full_messages_in_model` menambahkan lookup nama atribut yang diprioritaskan berdasarkan key model.
- `ValidationRule::strict(true)` menandai kegagalan sebagai strict. `ValidationSet::validate_strict` mengembalikan `StrictValidationError` pada kegagalan strict pertama. `validate` biasa tetap menambahkan error dan melanjutkan.
- `DynamicComparisonOptions` menghitung setiap target dari model pada saat validasi melalui closure.
- `cast_numeric_string` dan `validate_numeric_string` mengurai input string sebagai angka sebelum numericality rules; string kosong atau tidak valid menghasilkan `not_a_number`.
- `NumericalityOptions` menyediakan batas, `other_than`, rentang inklusif/eksklusif, integer, ganjil, dan genap; `DynamicNumericalityOptions` menghitung target serta kondisi `only_integer` dari model saat berjalan.
- `validate_length_with_options` menerima minimum, maximum, exact (`is`), `in_range` (`..=`), atau `exclusive_range` (`..`) dan pesan `too_short`, `too_long`, atau `wrong_length` dengan `%{count}`. `allow_nil` melewati `Option::None`; `allow_blank: false` membuat batas minimum default 1 jika minimum/exact tidak ditentukan.
- `DynamicLengthOptions` dan `validate_length_with_model` menerima closure untuk menghitung batas length dari model saat validasi.
- `VirtualAcceptanceAttribute` menyimpan nilai checkbox opsional; implementasikan `VirtualAcceptanceAccess` agar `validate_model_acceptance` menemukan field model.
- `validate_model_acceptance_with_values` menerima daftar nilai persetujuan khusus yang dapat dihitung dari model; helper default tetap menerima `true` atau string `1`.
- `ConfirmationAttribute` menyimpan input konfirmasi virtual; `validate_model_confirmation` mendukung perbandingan case-insensitive dan mengaitkan error ke field konfirmasi.
- `validate_inclusion_with_model` / `validate_exclusion_with_model` menghitung daftar allowed/forbidden dari model; `validate_format_without` menolak regex yang cocok dan `validate_format_with_model` menerima regex dinamis.
- Inclusion/exclusion juga menerima range inclusive/exclusive melalui helper `*_range`; varian `*_range_with_model` menerima closure untuk range dinamis.
- Untuk field array, `validate_inclusion_each` mensyaratkan semua item berada di daftar; `validate_exclusion_any` gagal bila ada item yang dilarang.
- Varian `_with_model` menghitung daftar allowed/forbidden tersebut dari model pada saat validasi.
- `FormatOptions` memeriksa bahwa tepat satu opsi `with` atau `without` disediakan.
- `FormatOptions.multiline` harus aktif bila pattern memakai `^` atau `$`; opsi tersebut mengaktifkan anchor per baris. Anchor string `\\A` dan `\\z` tidak memerlukan opsi tersebut.
- Beberapa `.when(...)` digabung dengan AND; beberapa `.unless(...)` digabung sebagai pengecualian OR.
- `declare_model_validations!` membuat `ValidationSet` terkait tipe model dan mengimplementasikan `Validate` dengan context.
- `ValidationSet::add_each` atau `validation_each` menerapkan callback yang sama ke beberapa attribute, serupa Rails `validates_each`.
- Rule tanpa `.on(...)` berjalan pada semua context; `.on(...)` membatasi rule ke context yang disebut.

Rust tidak memiliki refleksi field seperti Rails. Karena itu accessor nilai untuk opsi umum dan trait acceptance virtual dideklarasikan eksplisit oleh model. DSL ini berupa macro deklaratif, bukan derive proc macro.

Catalog ini menyediakan lookup locale lokal, fallback locale berantai, dan interpolasi template, bukan backend global Rails I18n. Aplikasi dapat membangun katalog sendiri atau mengadaptasikan sumber terjemahan aplikasinya ke `ValidationCatalog`.

Validator presence memakai `IsPresent`: `false`, string whitespace, JSON null/false, dan koleksi kosong dianggap blank; nilai numerik, termasuk nol, dianggap present.

Modul `numericality_options` menjadi facade ekspor; setter dynamic dan setiap validator berada dalam file terpisah. Implementasi `NumericalValue` dikelompokkan per tipe angka karena Rust mengharuskan seluruh method dari satu trait berada dalam satu blok `impl`.

Modul `length` mengikuti pola yang sama: validator dan setter dynamic memiliki file terpisah; implementasi `HasLength` tetap dikelompokkan per tipe karena method trait harus didefinisikan bersama.

Modul `validation_rule` memisahkan builder, eksekusi rule, opsi, dan integrasi `AttributeSet`. `ValidationRule` tetap menjadi facade publik agar pemanggil tidak perlu mengubah import.

Modul `inclusion` juga menjadi facade; fungsi daftar, range, dan varian dinamis berada dalam file terpisah dan saling memakai validator dasar.
