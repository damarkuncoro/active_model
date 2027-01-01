# Studi kasus: ActiveModel API

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Membuat model dari map atribut dan membaca subset field berdasarkan nama. | Menyamakan pola inisialisasi hash dan akses atribut yang umum pada ActiveModel. | Implementor struct model. | Saat membangun form object, DTO, atau model tanpa database. | Trait `ActiveModelApi`, `AttributeAccess`, `SliceAttributes`, dan `ValuesAt`. | Implementasikan `AttributeAccess`, sediakan `Default`, lalu panggil `from_attributes` dengan map opsional. |

## Contoh runnable

Padanan ringkas untuk `Person.new(name: 'bob', age: '18')` ada di [`examples/person_api.rs`](../../examples/person_api.rs). Contoh ini menghasilkan nama `bob`, umur `18`, dan `valid: true`. Contoh yang sama juga memastikan instance default gagal validasi dengan pesan `name: can't be blank`.

Untuk konstruksi bertahap yang mudah dibaca, contoh yang sama juga memakai builder generik:

```rust
let person = ActiveModelBuilder::<Person>::new()
    .set_attribute("name", "bob")
    .set_attribute("age", "18")
    .build_validated()?;
```

```bash
cargo run --example person_api
cargo run --example email_contact
cargo run --example active_model_api
cargo run --example active_model_api_edge_cases
cargo run --example active_model_api_guide
```

`email_contact` adalah padanan ringkas untuk guide Ruby `EmailContact`: macro mendaftarkan field dan accessor, `ActiveModelApi::from_attributes` mengisi model, `Validate` memeriksa presence, dan `deliver` mengembalikan error bila model tidak valid.
Macro validasi menerima `presence: ["name", "email", "message"]` untuk deklarasi presence singkat pada model yang mengimplementasikan `AttributeAccess`.

Ruby `EmailContact.new(name: ..., email: ..., message: ...)` dapat ditulis dengan builder agar assignment Rust tetap mudah dibaca. Rust tidak memiliki keyword arguments, jadi nama method builder menunjukkan field yang diisi. Getter atribut tetap statis:

```rust
let email_contact = EmailContact::builder()
    .name("David")
    .email("david@example.com")
    .message("Hello World")
    .build_validated()?;

assert_eq!(email_contact.name().as_deref(), Some("David"));
```

Gunakan `declare_active_model!` untuk mendeklarasikan struct, schema/accessor, typed builder, dan validasi dalam satu blok. Field seperti `.name(...)` dan `.email(...)` diperiksa compiler. Untuk model yang perlu deklarasi terpisah, `declare_model_attributes!` dan `declare_model_validations!` tetap tersedia. Untuk map atau nama atribut dinamis, `ActiveModelBuilder<M>` menerima bulk assignment dan `set_attribute`; `.build_validated()` juga menjalankan `Validate`.
Jika model memakai validasi context, gunakan `.build_validated_with_context(Some("create"))`; factory menyediakan method dengan nama yang sama untuk baseline reusable.

Input yang datang dari form dapat diteruskan sebagai strong parameters. Panggil `.permit(...)` sebelum `assign_parameters`; builder dan factory menolak parameter yang belum dipermit:

```rust
let parameters = AttributeParameters::unpermitted(attributes).permit(["name", "email"]);
let email_contact = ActiveModelBuilder::<EmailContact>::new()
    .assign_parameters(&parameters)?
    .set_attribute("message", "Hello World")
    .build_validated()?;
```

Untuk membuat beberapa instance dengan nilai dasar yang sama, gunakan factory generik lalu timpa field per instance:

```rust
let factory = ModelFactory::<EmailContact>::new()
    .assign_attributes(&attributes)
    .set_attribute("message", "Hello World");

let contact = factory.build_validated()?;
let overrides = Map::from_iter([(String::from("email"), json!("other@example.com"))]);
let contact_with_override = factory
    .builder()
    .assign_attributes(&overrides)
    .build_validated_with_context(Some("create"))?;
```

Factory mengulang konfigurasi atribut, bukan instance model; `assign_attributes` menetapkan baseline sekaligus, `assign_parameters` menerima baseline hanya setelah parameter dipermit, `set_attribute` mengubah satu nilai dasar, dan setiap `build` membuat instance baru dari schema default model. `factory.builder()` memulai builder baru dengan baseline tersebut, sehingga override dan validation context dapat dirangkai sesuai kebutuhan.

`ActiveModelApi::from_attributes(None)` mengembalikan model default. Jika map diberikan, semua key di-assign lewat `AttributeAccess::assign_attributes`; model yang memakai `AttributeSet` mendapatkan casting dan assignment atomik dari schema.

Untuk meniru `assign_attributes(name: ..., status: ...)` pada model yang sudah ada, panggil `assign_attributes(&map)` berulang kali. Key yang tidak dikirim pada assignment berikutnya tetap tidak berubah; contoh terverifikasi ada di `cargo run --example attribute_assignment`.

`ActiveModelApi::from_parameters` menerima `AttributeParameters` dan menolak parameter yang belum dipermit, termasuk saat model diinisialisasi.

Untuk komposisi beberapa model bertingkat, lihat [studi kasus relasi antar-model](./relasi_model.md). Child disimpan sebagai field struct bertipe Rust dan error dapat diimpor dengan prefix nested.

Error builder dibagi menurut tahapnya: `.assign_parameters` mengembalikan `AttributeAssignmentError::ForbiddenAttributes` jika belum dipermit; `.build()` mengembalikan `AttributeError` untuk key yang tidak dikenal atau nilai yang gagal dicast; `.build_validated()` mengembalikan `ModelBuildError::Validation` untuk model yang assignment-nya berhasil tetapi tidak lolos validasi. `email_contact` memeriksa tiap kasus tersebut.

`slice_attributes` menghasilkan map owned yang hanya berisi key yang ada. `values_at` mempertahankan urutan permintaan dan memberi `None` untuk key yang tidak ada. Ini padanan eksplisit Rust untuk `ActiveModel::Access`; Rust tidak memanggil method field secara dinamis.

`declare_model_attributes!` mendeklarasikan schema sekaligus getter/setter; `declare_attribute_accessors!` dapat dipakai saat schema dibuat terpisah. `declare_attribute_aliases!` dapat membuat alias getter/setter. Contohnya ada di `cargo run --example attribute_accessors` dan `cargo run --example attribute_aliases`.

Contoh edge case menunjukkan inisialisasi tanpa parameter, key yang hilang, dan kegagalan assignment untuk key di luar schema.

## Studi kasus mengikuti Rails guide

Rails menggunakan `EmailContact` untuk memperlihatkan assignment, `to_model`, naming, translation, dan validasi dalam satu objek ([Active Model Basics: API](https://guides.rubyonrails.org/active_model_basics.html#api)). Padanan Rust ada pada `examples/active_model_api_guide.rs`:

- `ActiveModelApi::from_attributes` mengisi tiga field dari map input.
- `declare_attribute_accessors!` membuat getter/setter statis untuk `name`, `email`, dan `message`.
- `Conversion::to_model` mengembalikan referensi ke objek yang sama.
- `ActiveModelName` memberi model name `EmailContact`.
- `ValidationCatalog::human_attribute_name_for_model` memakai nama atribut model-scoped, dengan fallback nama locale global lalu humanize.
- `ValidationCatalog::human_model_name` membaca terjemahan nama model per locale dengan nama human `ModelName` sebagai fallback.
- `Validate` meloloskan contact lengkap dan menghasilkan tiga full message untuk contact kosong.
- `deliver` mengantrekan pesan hanya saat valid; input kosong mengembalikan tiga error dan tidak diteruskan.

Padanan ini mencakup kontrak model Rust. Integrasi `form_with` dan rendering Action View tetap berada di sisi Rails karena crate Rust tidak menjadi objek Action Pack.
