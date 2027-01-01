# Dokumentasi `active_model_rs` (Rust)

Dokumen ini mencatat API publik crate dengan kerangka **Apa, Mengapa, Siapa, Kapan, Di mana, Bagaimana**. API ini terinspirasi Rails Active Model; tabel ini menjelaskan perilaku implementasi Rust yang tersedia sekarang.

Impor trait umum:

```rust
use active_model_rs::prelude::*;
```

## Struktur source

Method inherent dan helper mandiri ditempatkan satu per file. Method dalam deklarasi trait tetap berada bersama kontrak trait, dan implementasi trait berada dalam satu blok `impl`; memecahnya memerlukan trait tambahan atau perubahan API. Macro di `lib.rs` juga dapat terbaca sebagai fungsi oleh pencarian regex sederhana.

## 1. Validations

| API | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `Validate::validate` | Mengisi koleksi error dari aturan model | Menyatukan validasi model | Implementor model | Saat memeriksa model | `validations` | Panggil validator dan berikan `&mut Errors` |
| `is_valid` | Mengembalikan `true` bila tidak ada error | Cek ringkas validitas | Pemakai model | Sebelum menerima atau menyimpan perubahan | Default method pada `Validate` | Membuat `Errors`, memanggil `validate`, cek kosong |
| `errors` | Mengembalikan hasil validasi | Membaca semua kegagalan | Pemakai model | Saat menampilkan atau memproses pesan | Default method pada `Validate` | Membuat koleksi lalu memanggil `validate` |
| `ValidationSet` / `ValidationRule` | Menyusun validasi per model | Mengganti daftar aturan manual dengan kumpulan reusable | Implementor model | Saat aturan perlu konteks atau kondisi | `validations::validation_set` | Tambahkan rule yang berisi validator dan opsi `on`, `when`, atau `unless`; opsi umum tersedia melalui `allow_nil`, `allow_blank`, `strict`, `message`, `count`, dan `interpolate`; pesan mengenali `%{attribute}`, `%{translated_attribute_name}`, `%{value}`, dan `%{count}` |
| `ValidationSet::add_each` / `validation_each` | Menjalankan callback yang sama untuk beberapa nama attribute | Menghindari duplikasi rule per field | Implementor model | Saat tiap field memakai pemeriksaan serupa | `validations::validation_set` | Berikan nama attributes dan closure `(&Model, attribute, &mut Errors)` |
| `ValidationSet::rules_for` / `attributes` | Menginspeksi rule per attribute atau daftar attribute tervalidasi | Menampilkan konfigurasi validasi pada model | Implementor model / tooling | Saat membuat dokumentasi, form, atau diagnostic | `validations::validation_set` | `rules_for` menjaga urutan deklarasi; `attributes` unik dan terurut |
| `ValidationSet::remove_attribute` / `clear` | Menghapus sebagian atau seluruh rule | Menyusun ulang ruleset | Implementor model | Saat konfigurasi berubah | `validations::validation_set` | Kembalikan rule yang dihapus atau kosongkan set |
| `ValidationRule::except_on` | Melewati rule untuk context tertentu | Mendukung pengecualian context tanpa predicate khusus | Implementor model | Saat aturan berlaku di semua context kecuali beberapa | `validations::validation_rule` | Berikan iterator nama context yang dikecualikan |
| `ValidationRule::on` / `on_any` | Membatasi rule pada satu atau beberapa context | Mendukung alur validasi seperti create/update | Implementor model | Saat aturan hanya relevan pada lifecycle tertentu | `validations::validation_rule` | Panggil `.on(name)` atau `.on_any([name, ...])`; rule berjalan jika context cocok |
| Context default pada `ValidationRule` | Menjalankan rule tanpa `.on(...)` di setiap context | Menjaga validasi umum tetap aktif saat validasi context tertentu | Implementor model | Saat rule berlaku lintas create/update atau context khusus | `validations::validation_rule` | Biarkan `.on` kosong; rule hanya terfilter jika `.on(context)` ditetapkan |
| `declare_model_validations!` | Mendeklarasikan rules terkait tipe model dan menghubungkannya ke `Validate` | Menaruh daftar rule pada deklarasi model | Implementor model | Saat memakai `ValidationSet` sebagai definisi rule model | Macro crate root | Berikan tipe dan ekspresi `ValidationRule`; macro membuat `validation_rules` dan implementasi `Validate` termasuk context |
| `ValidationSet::validate_strict` | Mengembalikan error typed pada kegagalan strict pertama | Mendukung alur validasi yang harus berhenti | Pemanggil rule set | Saat salah satu rule memakai `.strict(true)` | `validations::validation_set` | Mengembalikan `Result<(), StrictValidationError>` sambil menambahkan error ke `Errors` |
| `errors_with_context` / `is_valid_with_context` | Menjalankan aturan pada konteks tertentu | Memisahkan aturan create/update atau alur lain | Pemakai model | Saat validasi tergantung tahap lifecycle | `Validate` | Implementasikan `validate_with_context` dan kirim nama konteks |
| `ValidateWithCallbacks::validate_with_callbacks` | Menjalankan hook dan normalisasi sebelum validasi | Menyediakan lifecycle validation terpadu | Pemakai model yang mengimplementasikan `Callbacks` | Saat ingin menjalankan callback validation | `validations::validate_with_callbacks` | Memanggil `before_validation`, hook `normalize_attributes`, validasi konteks, lalu `after_validation`; kegagalan normalisasi masuk ke error `base` dengan kind `normalization` |
| `validate_presence` / `validate_absence` | Memeriksa ada atau kosong | Menjaga field wajib atau terlarang | Implementor `Validate` | Saat aturan field membutuhkan kehadiran | `validations::presence` | Memeriksa trait `IsPresent`; `false`, whitespace, null, dan koleksi kosong blank, sementara angka termasuk 0 dianggap present |
| `validate_acceptance` | Mencocokkan nilai dengan daftar nilai yang diterima | Memeriksa persetujuan eksplisit | Implementor `Validate` | Untuk checkbox atau persetujuan | `validations::acceptance` | Memakai `AcceptanceValue`; `allow_nil` mengatur nilai `None` |
| `ConfirmationAttribute` / `validate_model_confirmation` | Menyimpan nilai konfirmasi virtual dan membandingkan string | Mengikuti confirmation field yang tidak disimpan | Implementor model | Untuk password/email confirmation | `validations::confirmation` | Implementasikan `ConfirmationAccess`; ketidakcocokan ditambahkan ke error key `<attribute>_confirmation`; konfirmasi `None` dilewati |
| `VirtualAcceptanceAttribute` / `validate_model_acceptance` | Menyimpan dan memvalidasi checkbox virtual | Menghubungkan persetujuan yang bukan field database | Implementor model | Untuk field syarat atau konfirmasi virtual | `validations::acceptance` | Simpan state checkbox dan implementasikan `VirtualAcceptanceAccess` untuk nama key model |
| `validate_acceptance_values` / `validate_model_acceptance_with_values` | Mencocokkan acceptance virtual dengan daftar nilai khusus statis atau dinamis | Mendukung nilai checkbox/consent aplikasi sendiri | Implementor model | Saat nilai accepted bukan hanya `true` atau string `1` | `validations::acceptance` | Berikan slice atau closure yang menghasilkan `AcceptanceValue`; atur `allow_nil` secara eksplisit |
| `validate_checkbox_acceptance` | Menerima `true` atau string `"1"` | Meniru nilai checkbox bawaan Rails | Implementor `Validate` | Untuk field checkbox standar | `validations::acceptance` | Nilai kosong dilewati; nilai lain menghasilkan error |
| `validate_length` | Memeriksa panjang minimum, maksimum, atau tepat | Membatasi panjang string/koleksi | Implementor `Validate` | Saat memvalidasi teks atau koleksi | `validations::length` | Memerlukan implementasi `HasLength` |
| `validate_length_with_options` / `LengthOptions` | Memeriksa minimum, maximum, panjang exact (`is`), atau rentang (`in`/`within`) inklusif maupun eksklusif | Menyediakan opsi length Rails umum | Implementor `Validate` | Saat mengatur batas panjang dengan pesan khusus | `validations::length` | Gunakan `in_range` untuk `..=` atau `exclusive_range` untuk `..`; `allow_nil` melewati `None`, `allow_blank: false` memberi minimum default 1; pesan dapat memakai `%{count}` |
| `validate_length_with_model` / `DynamicLengthOptions` | Menghitung batas panjang dari model saat validasi | Mendukung minimum/maximum/exact/range yang bergantung state model | Implementor `Validate` | Saat batas length berasal dari method atau closure | `validations::length` | Isi closure untuk `minimum`, `maximum`, `exact`, atau `within` |
| `validate_numericality` | Memeriksa batas numerik | Menegakkan rentang angka | Implementor `Validate` | Untuk angka dengan batas | `validations::numericality` | Menerima batas greater/less/equal |
| `validate_numericality_with_options` / `validate_numericality_with_model` | Memeriksa batas, rentang inklusif/eksklusif, other-than, integer, ganjil, atau genap | Mencakup opsi numericality Rails umum, termasuk target closure | Implementor `Validate` | Untuk aturan angka yang memerlukan batas atau parity | `validations::numericality_options` | Gunakan `NumericalityOptions` untuk batas statis atau `DynamicNumericalityOptions` untuk closure target dan kondisi `only_integer` |
| `cast_numeric_string` / `validate_numeric_string` | Mengubah input angka berbentuk string sebelum validasi | Memvalidasi nilai form yang belum dicast model | Implementor `Validate` | Saat menerima string angka dari form | `validations::numericality_options` | Parse string finite menjadi `f64`; input kosong/tidak valid menghasilkan `None` atau error `not_a_number` |
| `validate_format` | Memeriksa kecocokan regex | Memvalidasi bentuk teks | Implementor `Validate` | Untuk email, kode, atau pola teks | `validations::format` | Mencocokkan regex terhadap `&str` |
| `validate_format_without` / `validate_format_with_model` | Memeriksa pola yang tidak boleh cocok atau pola dinamis | Mendukung opsi Rails `without` dan pattern dari model | Implementor `Validate` | Saat pola tergantung nilai model atau harus dikecualikan | `validations::format` | Berikan regex statis atau closure; regex invalid menghasilkan error konfigurasi |
| `FormatOptions` / `validate_format_with_options` | Memastikan tepat satu pola `with` atau `without` aktif dan anchor baris dinyatakan eksplisit | Menolak deklarasi format yang ambigu atau rentan salah konfigurasi | Implementor `Validate` | Saat mengatur validasi format sebagai opsi rule | `validations::format` | Isi satu dari `with` atau `without`; `^`/`$` memerlukan `multiline: true`, yang mengaktifkan anchor per baris; selain itu gunakan `\\A`/`\\z` |
| `validate_inclusion` / `validate_exclusion` | Memeriksa apakah nilai ada atau tidak ada dalam daftar | Membatasi pilihan nilai | Implementor `Validate` | Untuk enum domain atau daftar yang dilarang | `validations::inclusion` | Membandingkan nilai dengan slice |
| `validate_inclusion_with_model` / `validate_exclusion_with_model` | Menghitung daftar nilai dari model pada setiap validasi | Membuat daftar allowed/forbidden dinamis | Implementor `Validate` | Saat daftar pilihan bergantung pada state model | `validations::inclusion` | Berikan closure `&Model -> Vec<Value>` |
| `validate_inclusion_range` / `validate_exclusion_range` | Membandingkan nilai dengan Rust range inclusive atau exclusive | Mendukung clusivity berdasarkan interval, bukan daftar tetap | Implementor `Validate` | Saat domain nilai berupa angka, waktu, atau tipe terurut | `validations::inclusion` | Berikan `RangeBounds`; `..` dan `..=` mempertahankan semantik batas Rust |
| `validate_inclusion_range_with_model` / `validate_exclusion_range_with_model` | Menghitung range dari model lalu memeriksa nilai | Mendukung interval yang berubah sesuai state model | Implementor `Validate` | Saat batas range berasal dari field atau method model | `validations::inclusion` | Berikan closure yang mengembalikan range |
| `validate_inclusion_each` / `validate_exclusion_any` | Memeriksa seluruh item dari attribute berupa slice | Mengikuti clusivity Rails untuk array nilai | Implementor `Validate` | Saat input multiple select atau daftar role | `validations::inclusion` | Inclusion gagal bila satu item tidak ada di daftar; exclusion gagal bila satu item masuk daftar terlarang |
| `validate_inclusion_each_with_model` / `validate_exclusion_any_with_model` | Menghasilkan daftar allowed/forbidden dinamis lalu memeriksa slice | Mendukung multiple select yang opsinya bergantung pada model | Implementor `Validate` | Saat daftar role atau pilihan berubah menurut state model | `validations::inclusion` | Berikan closure `&Model -> Vec<Value>` |
| `validate_confirmation` | Membandingkan dua nilai | Memeriksa field konfirmasi | Implementor `Validate` | Untuk password atau input ulang | `validations::confirmation` | Membutuhkan `PartialEq` |
| `validate_comparison` / `validate_comparison_with_model` | Memeriksa greater/less/equal/other-than | Membandingkan field dengan target statis atau dari model | Implementor `Validate` | Untuk aturan relasional umum | `validations::comparison` | Gunakan `ComparisonOptions` atau closure pada `DynamicComparisonOptions` |
| `ValidationRule::with_value_state` | Memberi rule accessor state nilai untuk opsi bersama | Menentukan perilaku `allow_nil` dan `allow_blank` tanpa refleksi | Implementor model | Saat rule perlu melewati nilai kosong | `validations::validation_rule` | Sediakan closure state (`Nil`, `Blank`, `Present`) dan formatter nilai untuk interpolasi pesan |
| `ValidationRule::with_registered_attribute` | Membaca state dan nilai dari `AttributeSet` berdasarkan key | Menghubungkan opsi umum dengan atribut dinamis tanpa accessor state manual | Model yang mengimplementasikan `AttributeAccess` | Saat validasi bekerja pada atribut terdaftar | `validations::validation_rule` | Rule menurunkan `Nil` dari key hilang/null dan `Blank` dari string whitespace atau container kosong |

Contoh penggunaan comparison:

```rust
use active_model_rs::{ComparisonOptions, Errors, validate_comparison};

fn main() {
    let minimum = 18;
    let mut errors = Errors::new();
    validate_comparison(
        "age",
        &16,
        ComparisonOptions {
            greater_than_or_equal_to: Some(&minimum),
            ..Default::default()
        },
        &mut errors,
        None,
    );
    assert_eq!(errors.len(), 1);
}
```

## 2. Errors

| API | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `Errors::new` | Membuat koleksi kosong | Menampung hasil validasi | Validator / pemakai model | Sebelum validasi | `errors` | Membuat `Errors` |
| `add` / `add_raw` | Menambahkan error | Menyimpan kegagalan aturan | Validator | Saat aturan gagal | `Errors` | Simpan attribute, kind, dan message |
| `on` / `get` | Mengambil error suatu attribute | Menampilkan error per field | UI / pemakai model | Setelah validasi | `Errors` | Filter berdasarkan nama attribute |
| `add_with_options` / `details` | Menyimpan dan membaca metadata tiap error | Mendukung UI/API yang butuh kind dan opsi structured | Validator / pemakai model | Saat error dibuat dan diproses | `Errors` | Simpan opsi `HashMap<String, Value>` dan kelompokkan per attribute |
| `import` | Mengimpor error dari model nested | Menampilkan kegagalan nested dengan path parent | Pemakai model | Setelah validasi child | `Errors` | Tambahkan prefix dotted dan pertahankan kind, message, serta opsi |
| `where_kind` / `added` | Mencari error berdasarkan kind | Memeriksa kegagalan tertentu | Pemakai model | Saat menentukan respons pada error tertentu | `Errors` | Cocokkan attribute dan kind |
| `attribute_names` | Mengambil attribute yang punya error | Membuat ringkasan field bermasalah | UI / pemakai model | Saat menampilkan daftar kegagalan | `Errors` | Hasil unik dan terurut |
| `full_messages` | Mengubah error menjadi pesan lengkap | Menampilkan pesan ke pengguna | UI | Saat merender hasil validasi | `Errors` | Menambahkan nama field ke pesan; `base` tanpa prefix |
| `full_messages_for` | Mengambil pesan lengkap satu attribute | Menampilkan error per field | UI | Saat merender field tertentu | `Errors` | Filter attribute lalu format pesan |
| `delete` | Menghapus dan mengembalikan error satu attribute | Membersihkan hasil parsial | Pemakai model | Saat aturan field dihitung ulang | `Errors` | Memindahkan error yang cocok keluar dari koleksi |
| `to_hash` / `inner` | Mengambil error sebagai map atau slice | Integrasi dengan kode pemanggil | Pemakai model | Saat memproses error | `Errors` | Klon map atau pinjam slice internal |
| `len` / `is_empty` / `clear` | Mengukur atau mengosongkan koleksi | Mengontrol hasil validasi | Validator / pemakai model | Sebelum atau sesudah validasi | `Errors` | Operasi langsung pada koleksi |

## 3. Dirty tracking dan attributes

| API | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `AttributeTracker::new`, `get`, `original`, `set` | Melacak satu nilai beserta nilai awalnya | Melihat perubahan nilai | Pemakai model | Saat field perlu dilacak | `dirty::AttributeTracker` | Membandingkan nilai saat ini dengan nilai awal |
| `change`, `is_changed` | Membaca status/perbedaan | Mengetahui field berubah | Pemakai model | Sebelum commit atau restore | `AttributeTracker` | Memberikan pasangan nilai awal dan saat ini |
| `changes_applied`, `restore` | Commit atau batalkan perubahan | Menyelaraskan atau memulihkan state | Pemakai model | Setelah simpan atau rollback | `AttributeTracker` | Menyalin nilai saat ini ke nilai awal atau sebaliknya |
| `Dirty` | Kontrak pelacakan perubahan model | Menghubungkan dirty state model | Implementor model | Saat memakai `ActiveModel` | `dirty::Dirty` | Implementasikan method untuk tipe sendiri; `AttributeSet` sudah mengimplementasikannya |
| `AttributeSet::register` | Mendaftarkan tipe dan default attribute | Menyiapkan casting dan baseline dirty tracking | Pemakai model | Saat membangun kumpulan attribute | `attributes::AttributeSet` | Pilih `AttributeKind` dan default `Value` opsional |
| `AttributeSet::register_with_default` | Membuat default lewat factory | Menghasilkan nilai awal berbeda untuk tiap registrasi | Pemakai model | Saat membangun schema attribute | `attributes::AttributeSet` | Berikan closure `FnOnce() -> Value`; closure dijalankan saat registrasi |
| `AttributeSet::register_with_user_default` | Membuat factory default yang asalnya ditandai dari aplikasi | Membedakan default aplikasi dari default schema | Pemakai model | Saat membuat schema per instance | `attributes::AttributeSet` | Factory berjalan saat registrasi; `has_user_provided_default` memeriksa origin khusus |
| `AttributeSet::register_type` | Mendaftarkan caster tipe kustom | Memakai representasi domain sendiri | Pemakai model | Saat aplikasi mendefinisikan tipe attribute | `attributes::AttributeTypeRegistry` | Berikan closure `Value -> Result<Value, String>` |
| `AttributeSet::register_custom` | Menghubungkan attribute ke caster kustom | Menerapkan tipe terdaftar pada satu key | Pemakai model | Saat mendeklarasikan attribute khusus | `attributes::AttributeSet` | Berikan key, nama type, dan default opsional |
| `AttributeSet::register_custom_with_default` | Mendaftarkan attribute kustom dengan factory default | Menghasilkan nilai awal khusus untuk tipe kustom | Pemakai model | Saat membangun schema attribute | `attributes::AttributeSet` | Berikan nama type dan closure `FnOnce() -> Value` |
| `AttributeSet::register_custom_with_user_default` | Mendaftarkan custom type dengan default aplikasi | Membedakan default aplikasi pada custom type | Pemakai model | Saat membangun schema attribute | `attributes::AttributeSet` | Berikan key, nama type, dan factory `FnOnce() -> Value` |
| `AttributeSet::assign` | Cast lalu menyimpan nilai | Menolak nilai yang tidak cocok tipe | Pemakai model | Saat menerima input attribute terdaftar | `attributes::AttributeSet` | Cast sesuai definisi; kembalikan `AttributeError` jika gagal |
| `AttributeSet::assign_attributes` | Meng-assign beberapa field sekaligus | Memudahkan mass assignment dengan cast | Pemakai model | Saat menerima object input | `attributes::AttributeSet` | Memproses salinan lalu commit seluruh perubahan hanya jika semua sukses |
| `AttributeSet::attribute_names` | Mengambil nama attribute terdaftar | Melihat schema dinamis yang tersedia | Pemakai model | Saat membuat form atau inspeksi | `attributes::AttributeSet` | Mengembalikan nama unik terurut |
| `AttributeSet::origin_for` / `was_user_provided` / `has_user_provided_default` | Mengetahui asal nilai | Membedakan default schema, default aplikasi, assignment, dan direct set | Pemakai model | Saat membedakan default dari input | `attributes::AttributeSet` | `AttributeOrigin` mencatat empat jalur asal nilai |
| `AttributeSet::register_required` / `validate_schema` | Memeriksa constraint required/non-null dan caster | Menemukan key tak terdaftar atau nilai schema yang invalid | Pemakai model | Saat memeriksa konsistensi schema | Mengembalikan `Ok(())` atau daftar `AttributeError` |
| `AttributeSet::inherit_schema` | Menyalin definisi dan normalizer yang belum ada dari schema induk | Mendukung schema model turunan secara eksplisit | Pemakai model | Saat membangun schema turunan | Berikan `&AttributeSet` induk; value milik instance induk tidak ikut disalin |
| `AttributeAccess` | Kontrak akses model berbasis nama key | Menghubungkan model dengan `AttributeSet` | Implementor model | Saat model ingin read/write dan mass assignment | Implementasikan `attribute_set` serta `attribute_set_mut`; method default menyediakan `attribute_names`, `read_attribute`, `write_attribute`, `assign_attributes`, dan `normalize_registered_attributes` |
| `AttributeParameters` / `assign_parameters` | Mengizinkan key tertentu sebelum mass assignment | Mencegah assignment key yang tidak di-whitelist | Pemakai model | Saat memproses input eksternal | `attributes` | Buat parameter unpermitted, panggil `permit`, lalu assign |
| `declare_attribute_accessors!` | Membuat getter/setter bertipe statis | Memberi akses ergonomis tanpa runtime reflection | Implementor model | Saat schema punya field bernama tetap | Macro crate | Deklarasikan key, tipe, getter, dan setter; setter memakai casting schema |
| `declare_model_attributes!` | Mendaftarkan schema dan menghasilkan accessors sekaligus | Mendekatkan deklarasi typed attributes pada model | Implementor model | Saat model memakai `AttributeSet` | Macro crate | Berikan key, Rust type, getter/setter, `AttributeKind`, dan default |
| `declare_attribute_aliases!` | Membuat getter/setter alias | Menyediakan nama alternatif untuk atribut | Implementor model | Saat API domain memakai nama field berbeda | Macro crate | Arahkan accessor alias ke getter/setter atribut utama |
| `ActiveModelApi::from_attributes` / `from_parameters` / `slice_attributes` / `values_at` | Membuat model dari map atau permitted parameters dan memilih nilai field | Menyediakan pola initializer, strong-parameter protection, serta access API | Implementor/pemakai model | Saat membangun form object atau DTO | `model` dan `attributes` | `Default` membuat model, input di-assign, dan parameter unpermitted ditolak |
| `AttributeSet::normalize_with` | Mendaftarkan normalisasi saat assignment dan lifecycle | Menjaga bentuk nilai konsisten | Pemakai model | Untuk trim, lowercase, atau normalisasi aplikasi | `attributes::AttributeSet` | Daftarkan closure idempotent; `null` dilewati kecuali `apply_to_nil` aktif. Override `Callbacks::normalize_attributes` untuk memanggil `normalize_registered_attributes` agar `validate_with_callbacks` menerapkannya otomatis |
| `AttributeSet::normalize_attribute` | Menerapkan ulang normalizer ke nilai tersimpan | Menormalkan nilai lama secara eksplisit | Pemakai model | Saat migrasi atau koreksi nilai yang sudah ada | `attributes::AttributeSet` | Cast, normalisasi, lalu cast kembali menurut tipe |
| `type_for_attribute` | Membaca tipe terdaftar | Memeriksa definisi attribute | Pemakai model | Saat memproses metadata | `AttributeSet` | Mengembalikan `Option<AttributeKind>` |
| `type_name_for_attribute` | Membaca nama type built-in atau kustom | Memeriksa definisi attribute | Pemakai model | Saat memproses metadata | `AttributeSet` | Mengembalikan nama jika attribute terdaftar |
| `set/get/remove/inner` | Menyimpan atau membaca nilai JSON | Menyediakan akses map langsung | Pemakai model | Untuk data atribut dinamis | `attributes::AttributeSet` | `set` menulis nilai langsung; `assign` memakai casting |
| `AttributeSet::attributes` / `AttributeAccess::attributes` | Mengambil semua nilai saat ini sebagai map nama/value | Menyediakan API hash attributes yang mudah dibaca | Pemakai model | Saat membuat payload atau inspeksi | `attributes` | Meminjam map current tanpa mengklon nilai |
| `changes` / `changed_values` / `attribute_was` / `attribute_change` | Membaca nilai awal dan perubahan saat ini | Mengetahui perubahan per field | Pemakai model | Sebelum restore atau commit | `attributes::AttributeSet` | Mengembalikan map perubahan atau nilai satu atribut |
| `previous_changes` / `restore_attribute` / `clear_attribute_change(s)` | Menyimpan perubahan commit terakhir atau mengelola field pilihan | Menyediakan Dirty API per atribut | Pemakai model | Setelah commit, rollback, atau perhitungan ulang | `attributes::AttributeSet` | `changes_applied` menyimpan snapshot dan restore/clear bekerja per key atau daftar key |
| `attribute_changed` / `attribute_changed_from_to` / `attribute_previous_change` / `attribute_previously_changed` / `attribute_previously_was` | Memeriksa transisi current atau commit sebelumnya | Mendukung aturan dan alur berdasarkan perubahan tepat | Pemakai model | Sebelum dan sesudah commit | `attributes::AttributeSet` | Cocokkan pasangan nilai current atau gunakan `from`/`to` opsional |
| `AttributeKind` | Memilih casting JSON/string/integer/float/boolean/date/time/datetime/decimal/binary | Menyimpan nilai dengan representasi Rust bertipe | Pemakai model | Saat mendaftarkan attribute | `attributes::AttributeKind` | `assign` menghasilkan `AttributeValue`; API `get` tetap memberi JSON |
| `get_typed` / `AttributeValue` | Membaca nilai Rust bertipe | Mengakses chrono date/time, decimal, dan byte vector tanpa kehilangan tipenya | Pemakai model | Setelah registrasi dan assignment typed | `attributes::AttributeSet` | Ambil `Option<&AttributeValue>`; nilai decimal memakai `DecimalValue` teks eksak |

## 4. Naming, conversion, dan ActiveModel

| API | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `ModelName::new` | Membuat nama singular, plural, human, route, dan key | Mengikuti konvensi nama model | Implementor model | Saat mendefinisikan `ActiveModelName` | `naming::ModelName` | Mengubah nama tipe ke snake case, mempertahankan batas acronym, dan memakai aturan plural sederhana |
| `ModelName::with_inflections` | Membuat nama dengan singular/plural khusus | Mendukung infleksi domain, kata tak beraturan, dan kata uncountable | Implementor model | Saat aturan otomatis tidak cocok | `naming::ModelName` | Berikan nama tipe, singular, dan plural eksplisit; nilai singular/plural sama mendapat `route_key` bersuffix `_index` |
| `ModelName::is_uncountable` | Memeriksa apakah bentuk singular sama dengan bentuk plural | Menyediakan predicate naming seperti ActiveModel::Name | Pemakai model | Saat menentukan route collection | `naming::ModelName` | Membandingkan field `singular` dan `plural` |
| `ModelName::with_namespace` | Membuat naming key untuk model qualified di dalam namespace | Menyamakan `param_key`, route, collection, dan i18n key untuk model namespaced | Implementor model | Saat tipe model punya namespace seperti `Admin::User` | `naming::ModelName` | Berikan nama qualified dan namespace; nama collection menjadi `admin/users`, param key tetap `user` |
| `ModelName::with_namespaced_inflections` | Membuat naming key namespaced dengan bentuk singular/plural eksplisit | Mendukung kata irregular pada namespace, seperti `Admin::Person` | Implementor model | Saat pluralisasi otomatis tidak cocok | `naming::ModelName` | Berikan nama qualified, namespace, singular, dan plural; collection menjadi `admin/people` |
| `ActiveModelName::model_name` | Menghubungkan tipe dengan `ModelName` | Menyediakan nama model pada trait | Implementor model | Saat memakai `ActiveModel` | `naming::ActiveModelName` | Kembalikan `ModelName` dari method statis |
| `Conversion::to_key` | Menyediakan key record opsional | Menentukan identitas model | Implementor model | Saat menghasilkan param atau status persisted | `conversion::Conversion` | Kembalikan `Option<Vec<String>>` |
| `Conversion::to_model` | Mengembalikan representasi model objek itu sendiri | Mendukung helper yang meminta model interface | Pemakai model | Saat meneruskan objek sebagai model | `conversion::Conversion` | Default method meminjam `self` |
| `is_persisted` / `param_delimiter` / `to_param` / `to_partial_path` | Menentukan kelayakan key, format parameter URL, dan path partial | Menyesuaikan konversi route dengan status serta naming model | Implementor dan pemakai model | Saat membentuk route/view path | Default method `Conversion` | `is_persisted` default `false`; delimiter default `-`; `to_partial_path` memakai `ActiveModelName`; gunakan `_for` untuk nama eksplisit |
| `persisted` / `is_new_record` | Menentukan status record dari conversion hook | Menjaga status model dan URL conversion tetap selaras | Pemakai model | Saat menentukan status record | `model::ActiveModel` | Default membaca `Conversion::is_persisted`; implementor dapat menentukan status domain |
| `validate_and_save` | Memvalidasi lalu menerapkan perubahan jika valid | Menyediakan langkah model tingkat tinggi | Pemakai model | Sebelum persistence aplikasi | `model::ActiveModel` | Memanggil errors; sukses menjalankan `changes_applied`, bukan database write |

## 5. Serialization dan callbacks

| API | Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|---|
| `ActiveModelSerializer::as_json` | Mengubah `Serialize` ke `serde_json::Value` | Mendapat representasi JSON | Pemakai model | Saat membentuk response atau payload | `serialization` | `serde_json::to_value` |
| `serializable_hash` / `serializable_hash_with*` | Menghasilkan map atribut terserialisasi seperti ActiveModel Ruby | Menyediakan nama API serialization Rails di Rust | Pemakai model | Saat membentuk payload, memilih field, atau menyertakan nested values | `ActiveModelSerializer` | Alias untuk JSON value, field filters, includes, precomputed methods, dan opsi rekursif |
| `as_json_with_root` / `to_json_string_with_root` | Membungkus JSON di bawah root key yang dipilih | Mendukung payload dengan root model seperti opsi JSON Rails | Pemakai model | Saat consumer API mengharapkan wrapper model | `ActiveModelSerializer` | Berikan nama root dan opsi field teratas |
| `to_json_string` | Mengubah `Serialize` ke string JSON | Menulis atau mengirim JSON | Pemakai model | Saat butuh teks JSON | `ActiveModelSerializer` | `serde_json::to_string` |
| `as_json_with` / `to_json_string_with` | Menyaring field dengan `only` dan `except` | Membatasi field yang dikeluarkan | Pemakai model | Saat membuat payload subset | `ActiveModelSerializer` | Berikan `SerializationOptions`; filter berlaku pada object teratas |
| `ExtendedSerializationOptions` / `NestedSerializationOptions` | Menyaring nested object/array dan menambah output method | Menyediakan serialisasi asosiasi bertingkat | Pemakai model | Saat membangun JSON response | `ActiveModelSerializer` | Berikan opsi rekursif serta nilai method yang sudah dihitung |
| `ActiveModelXmlSerializer` / `NestedXmlSerializationOptions` | Membuat XML dari tipe Serde | Mendukung payload XML dan association nested | Pemakai model | Saat integrasi meminta format XML | `serialization` | Atur root, only/except, nested include, method values, escaping, type markers, dan dasherize tag |
| `ValidationCatalog` / `full_messages_in` | Menggunakan template locale dan nama atribut lokal | Menyajikan pesan sesuai bahasa aplikasi | Validator / UI | Saat membentuk atau merender error | `validations::i18n` dan `Errors` | Pilih katalog dan locale, dengan fallback humanize |
| `ValidationCatalog::insert_model_message` / `insert_attribute_message` / `ValidationRule::with_model_key` | Memilih pesan locale berdasarkan model dan attribute | Menyesuaikan copy error dengan konteks model | Validator | Saat satu kind error butuh pesan berbeda per model/field | `validations::i18n` | Lookup attribute, model, lalu global locale; `.message` eksplisit tetap menang |
| `ValidationCatalog::insert_model_name` / `human_model_name` | Menyimpan dan membaca nama human model per locale | Mendukung label model seperti `ActiveModel::Name#human` | UI / implementor model | Saat menampilkan nama model terlokalisasi | `validations::i18n` | Lookup `(locale, model_key)` lalu gunakan nama human model sebagai fallback |
| `SecurePassword` | Membuat digest BCrypt dan autentikasi password | Menyimpan credential dengan hash | Model akun | Saat membuat atau memeriksa password | `secure_password` | Simpan `digest`, panggil `authenticate`, dan kirim digest lama untuk challenge |
| `Callbacks::before_validation` / `normalize_attributes` / `after_validation` | Hook lifecycle validasi | Memberi titik ekstensi sebelum dan sesudah pemeriksaan | Implementor model | Saat pemanggil menggunakan `validate_with_callbacks` | `callbacks::Callbacks` | Override hook yang diperlukan; trait `Callbacks` sendiri tidak menjalankan chain sampai `ValidateWithCallbacks` dipanggil |
| `CallbackChain::before` / `around` / `after` / `run` | Menjalankan callback per event dengan urutan dan abort | Menyediakan lifecycle hook reusable seperti create/update | Implementor dan pemanggil model | Di sekitar action domain | `callbacks::CallbackChain` | Registrasikan closures per event; `false` dari before/around/action menghentikan chain |

## Batas cakupan

Implementasi ini belum mencakup seluruh Rails Active Model. `ValidationCatalog` adalah katalog locale lokal, bukan backend global Rails I18n. `declare_model_validations!` dan `declare_attribute_accessors!` memakai deklarasi eksplisit karena Rust tidak melakukan runtime reflection. `SecurePassword` belum menyediakan reset token ActiveRecord. Railtie, ActiveRecord persistence hooks, dan serializer XML Rails yang identik belum tersedia; serializer XML crate menyediakan subset root/filter/include/methods. Model biasa tetap memerlukan accessor state eksplisit untuk opsi nil/blank; model dengan `AttributeAccess` dapat menggunakan `with_registered_attribute`. Numeric string helper saat ini menghasilkan `f64`. Source referensi Rails ada di [`docs/referensi/activemodel`](docs/referensi/activemodel).
