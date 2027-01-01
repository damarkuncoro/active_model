# Parity API dengan Rails Active Model 8.1.4.1

Dokumen ini memetakan daftar module dan class publik Rails Active Model ke API `active_model_rs` yang tersedia di source. Status menjelaskan cakupan fungsi, bukan kesamaan bentuk API. Rails memakai mixin, method dinamis, dan exception; Rust memakai trait, tipe, macro, dan `Result`, sehingga API tidak selalu dapat disamakan satu per satu.

## Module

| API Rails | Padanan di `active_model_rs` | Status | Batas yang diketahui |
|---|---|---|---|
| [ActiveModel::API](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/API.html) | `ActiveModelApi`, `ActiveModelBuilder`, `ActiveModel` | Sebagian | Inisialisasi dari atribut dan komposisi model tersedia. `persisted?` default Rails dan integrasi Action Pack/View tidak disediakan. |
| [ActiveModel::AttributeAssignment](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/AttributeAssignment.html) | `AttributeAccess`, `AttributeSet::assign_attributes`, `assign_parameters`, `assign_attributes_with_handler` | Sebagian | Unknown-key hook dapat disediakan per pemanggilan; tidak ada method override dinamis per class seperti Ruby `attribute_writer_missing`. |
| [ActiveModel::AttributeMethods](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/AttributeMethods.html) | `AttributeMethods`, `declare_attribute_methods!`, `declare_attribute_accessors!` | Sebagian | Pemeriksaan, clear, dan presence method dapat dihasilkan statis. Dynamic prefix/suffix, `method_missing`, dan arbitrary method dispatch Rails tidak tersedia. |
| [ActiveModel::Attributes](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Attributes.html) | `AttributeSet`, `AttributeDefinition`, `AttributeTypeRegistry`, `attribute_before_type_cast`, `declare_model_attributes!` | Sebagian | Schema, casting, raw input, default, normalisasi, dan tipe kustom tersedia. DSL class-level dan seluruh perilaku type casting Rails belum identik. |
| [ActiveModel::Callbacks](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Callbacks.html) | `Callbacks`, `CallbackChain`, `ValidateWithCallbacks`, `validate_with_callbacks` | Sebagian | Hook dan chain event terhubung dalam helper validasi, termasuk filter kondisi untuk before/around/after callback; event lifecycle persistence dan seluruh DSL/filter Rails belum tersedia. |
| [ActiveModel::Conversion](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Conversion.html) | `Conversion` | Sebagian | Konversi model, key, parameter, dan path tersedia; helper path mengikuti batas implementasi Rust dan tidak mengintegrasikan routing Rails. |
| [ActiveModel::Dirty](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Dirty.html) | `Dirty`, `AttributeDirty`, `AttributeTracker`, dirty state `AttributeSet` | Sebagian | Query per-attribute dan previous changes tersedia melalui trait extension; dynamic generated aliases dan persistence lifecycle methods Rails belum tersedia. |
| [ActiveModel::Lint](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Lint.html) | `Lint::check`, `LintFailure` | Sebagian | Memeriksa naming, `to_model`, konsistensi validasi, dan status persistence. Belum memiliki seluruh conformance tests Rails untuk integrasi Action Pack/View. |
| [ActiveModel::Model](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Model.html) | `ActiveModel`, `ActiveModelApi`, builder dan factory | Sebagian | Komposisi API model, validasi, conversion, naming, dan dirty state tersedia melalui trait. Tidak ada mixin tunggal dengan perilaku Rails yang sama. |
| [ActiveModel::Naming](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Naming.html) | `ActiveModelName`, `ModelName`, `Inflections` | Sebagian | Nama model, namespace, reusable irregular/uncountable/regex rules serta locale-specific rules dan fallback tersedia; locale rule database dan seluruh precedence Active Support belum identik. |
| [ActiveModel::SecurePassword](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/SecurePassword.html) | `SecurePassword`, `SecurePasswordAccess`, `declare_secure_password` | Sebagian | Integrasi field model, BCrypt, digest, autentikasi, challenge, confirmation, dan validasi tersedia; Rails Active Record persistence serta deklarasi `has_secure_password` yang menghasilkan accessor dengan konvensi Ruby belum sama. |
| [ActiveModel::Serialization](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Serialization.html) | `ActiveModelSerializer` | Sebagian | Serialisasi JSON dan opsi field/nested tersedia; kontrak `serializable_hash` Rails tidak seluruhnya sama. |
| [ActiveModel::Serializers](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Serializers.html) | `ActiveModelSerializer`, `ActiveModelXmlSerializer` | Sebagian | JSON dan XML tersedia dengan opsi filtering/nested; seluruh perilaku encoder dan serializer Rails belum dicakup. |
| [ActiveModel::Translation](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Translation.html) | `Translation`, `ValidationCatalog`, `ModelName` | Sebagian | Lookup model-level, katalog lokal, dan fallback locale tersedia; backend global, locale default aplikasi, pluralization, serta class inheritance tidak ada. |
| [ActiveModel::Type](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Type.html) | `AttributeKind`, `AttributeType`, `AttributeValue`, `AttributeTypeRegistry`, `DecimalValue` | Sebagian | Tipe serta registry casting tersedia; datetime ISO tanpa offset diperlakukan sebagai UTC, sementara zona aplikasi, precision options, registry/type API, dan seluruh aturan casting Rails belum identik. |
| [ActiveModel::VERSION](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/VERSION.html) | `version::{STRING, MAJOR, MINOR, TINY, PRE}` | Sebagian | Konstanta dihasilkan dari metadata Cargo. `TINY` memetakan komponen patch; crate tidak menyediakan object `Gem::Version`. |
| [ActiveModel::Validations](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Validations.html) | `Validate`, `ValidationState`, `ValidationSet`, `ValidationRule`, `validate_or_error_with_context`, `validate_attribute_numericality`, validator dan options | Sebagian | Validator, `is_valid`/`is_invalid`, context-aware error return, raw numeric string casting, strict result, custom validator, dan DSL tersedia. Registrasi class-level serta semua opsi Rails belum sepenuhnya identik. |

## Class

| API Rails | Padanan di `active_model_rs` | Status | Batas yang diketahui |
|---|---|---|---|
| [ActiveModel::EachValidator](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/EachValidator.html) | `ModelValidator<T>`, `validation_each` | Sebagian | Validator objek dan validasi per atribut tersedia; tidak mengikuti inheritance/configuration class Rails. |
| [ActiveModel::Error](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Error.html) | `Error`, `ErrorDetail` | Sebagian | Detail, pesan, rendering, `matches`, dan `strict_matches` tersedia; penyimpanan `base` record Rails tidak ada. |
| [ActiveModel::Errors](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Errors.html) | `Errors` | Sebagian | `messages`, `details`, add/query/delete/import/nested/full messages, `where_error`, pemeriksaan kind/pesan, hash berisi pesan penuh, `as_json`, alias `to_a`, iterasi, alias `size`, dan deduplikasi tersedia; beberapa helper dan integrasi backend I18n Rails belum ada. |
| [ActiveModel::ForbiddenAttributesError](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/ForbiddenAttributesError.html) | `AttributeAssignmentError::ForbiddenAttributes` | Sebagian | Kondisi terlindungi dapat ditolak melalui error enum Rust, bukan exception class Rails. |
| [ActiveModel::MissingAttributeError](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/MissingAttributeError.html) | `MissingAttributeError`, `AttributeAccess::read_required_attribute` | Sebagian | Akses wajib mengembalikan typed error jika nilai tidak ada; tidak ada perilaku database projection karena crate tidak mengelola persistence. |
| [ActiveModel::Name](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Name.html) | `ModelName` | Sebagian | Accessor nama inti termasuk `cache_key` dan representasi `to_s` tersedia; perbandingan dan seluruh inflection Rails belum identik. |
| [ActiveModel::NestedError](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/NestedError.html) | `NestedError` | Sebagian | Error dapat diimpor sebagai nested error; API delegasi Rails tidak seluruhnya tersedia. |
| [ActiveModel::RangeError](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/RangeError.html) | `RangeError`, `AttributeError::OutOfRange` | Sebagian | Overflow integer saat casting menghasilkan error bertipe dan `AttributeKind::integer_with_limit` menerima lebar 1–8 byte. Default integer memakai 4 byte; batas type casting Rails lainnya masih bisa berbeda. |
| [ActiveModel::StrictValidationFailed](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/StrictValidationFailed.html) | `StrictValidationError` | Sebagian | Kegagalan strict direpresentasikan sebagai nilai error dalam `Result`, bukan exception Rails. |
| [ActiveModel::UnknownAttributeError](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/UnknownAttributeError.html) | `AttributeError::UnknownAttribute` | Sebagian | Atribut tak dikenal direpresentasikan enum error Rust dengan konteks tipe/atribut. |
| [ActiveModel::ValidationError](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/ValidationError.html) | `ValidationError`, `validate_or_error`, `ModelBuildError::Validation` | Sebagian | Error publik membawa koleksi `Errors`; Rust mengembalikannya sebagai `Result`, bukan exception yang menyimpan record Rails. |
| [ActiveModel::Validator](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Validator.html) | `ModelValidator<T>` | Sebagian | Trait validator reusable tersedia; protokol lifecycle/configuration Ruby tidak tersedia. |

## Ringkasan

- **Padanan fungsional tersedia:** 0 API yang bentuknya benar-benar identik dengan Rails.
- **Sebagian:** 29 API.
- **Belum tersedia:** tidak ada API dari daftar ini yang belum memiliki padanan dasar.

Status “sebagian” disengaja: API Rust dapat menyediakan fungsi serupa tanpa menyalin bentuk runtime Ruby. Cakupan API dapat berubah; verifikasi ulang terhadap source dan examples saat menambah fitur.

## Referensi

- [Indeks Active Model Rails 8.1.4.1](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel.html)
- [ActiveModel::API](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/API.html)
- [ActiveModel::AttributeAssignment](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/AttributeAssignment.html)
- [ActiveModel::Validations](https://api.rubyonrails.org/v8.1.4.1/classes/ActiveModel/Validations.html)
