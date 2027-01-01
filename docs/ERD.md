# ERD konseptual `active_model_rs`

## Cakupan

Crate ini tidak menyediakan database, tabel, foreign key, atau persistence layer. Diagram berikut menggambarkan hubungan objek dan aliran data saat runtime. `Model` adalah struct milik aplikasi yang mengimplementasikan trait crate; hubungan pada diagram bukan relasi SQL.

## Diagram hubungan

```mermaid
flowchart TD
    ApplicationModel --> AttributeSet
    AttributeSet --> AttributeDefinition
    AttributeSet --> AttributeValue
    AttributeSet --> AttributeOrigin
    AttributeSet --> AttributeNormalizer
    AttributeSet --> AttributeTypeRegistry
    AttributeParameters --> ModelBuilder
    AttributeParameters --> ActiveModelApi
    ActiveModelApi --> ApplicationModel
    ApplicationModel --> BelongsTo
    ApplicationModel --> HasOne
    ApplicationModel --> HasMany
    BelongsTo --> AssociationIndex
    HasOne --> AssociationIndex
    HasMany --> AssociationIndex
    HasMany --> InverseForeignKey
    AssociationIndex --> RelatedModel
    ModelBuilder --> ApplicationModel
    ModelFactory --> ApplicationModel
    ModelFactory --> ModelBuilder
    ApplicationModel --> ValidationSet
    ValidationSet --> ValidationRule
    ValidationCatalog --> ValidationRule
    ApplicationModel --> Errors
    Errors --> ValidationError
    AttributeAssignmentError --> AttributeError
    ModelBuildError --> AttributeError
    ModelBuildError --> Errors
    NestedError --> ValidationError
```

Node pada diagram menunjukkan tipe atau kontrak. Panah berarti “menggunakan”, “menyimpan”, “membangun”, atau “menghasilkan”; rincian relasi ada pada tabel di bawah.

### Kardinalitas

| Sisi | Kardinalitas | Makna |
|---|---:|---|
| `ApplicationModel` → `AttributeSet` | 1 : 1 saat mengimplementasikan `AttributeAccess` | Model menyediakan satu set atribut untuk akses dinamis. |
| `AttributeSet` → `AttributeDefinition` | 1 : 0..N | Schema dapat mendaftarkan banyak definisi atribut. |
| `AttributeSet` → `AttributeValue` | 1 : 0..N | Instance menyimpan nilai untuk key yang terdaftar; nilai bisa belum diisi. |
| `AttributeSet` → `AttributeOrigin` | 1 : 0..N | Asal dicatat per key yang memiliki state. |
| `AttributeSet` → `AttributeNormalizer` | 1 : 0..N | Normalizer hanya ada pada key yang dikonfigurasi. |
| `AttributeParameters` → builder | 0..N parameter sets per builder | Setiap set harus dipermit sebelum masuk builder. |
| `AttributeParameters` → `ActiveModelApi` | 0..1 : 0..1 per initialization | `from_parameters` memeriksa izin lalu membuat model secara langsung. |
| `BelongsTo<T, K>` → target key | 0..1 : 1 | Menyimpan optional foreign key menuju target type `T`. |
| `HasOne<T, K>` → target key | 0..1 : 1 | Alias typed untuk satu target key. |
| `HasMany<T, K>` → target keys | 0..N : 0..N | Menyimpan child keys unik dan terurut. |
| Association wrapper → `AssociationIndex<K, T>` | 0..N : 1 saat resolve | Lookup eksplisit mengembalikan target bila key tersedia. |
| `HasMany` → inverse foreign key | 0..N : 0..N per sync call | `sync_inverse` mengisi inverse field melalui closure aplikasi untuk child yang ditemukan. |
| `ValidationSet` → `ValidationRule` | 1 : 0..N | Satu set mengurutkan nol atau lebih rule. |
| `ValidationRule` → `ValidationCatalog` | 0..N : 0..1 per rule | Rule dapat memakai satu catalog untuk label dan pesan locale. |
| `Errors` → `ValidationError` | 1 : 0..N | Satu koleksi memuat nol atau lebih error. |
| `NestedError` → `ValidationError` | 1 : 1 | Nested error membungkus satu error dengan path atribut bertingkat. |
| `ModelBuildError` → assignment error atau `Errors` | 1 : 1 variant | Build gagal karena schema/casting atau validasi model. |
| `AttributeAssignmentError` → `AttributeError` | 0..1 : 0..1 | Assignment error membungkus error schema/casting atau menandai parameter terlarang. |
| `ModelFactory` → hasil build | 1 : 0..N sepanjang waktu | Setiap panggilan build membuat instance baru; factory tidak menyimpan hasilnya. |

### Komposisi trait dan modul pendukung

```mermaid
flowchart TD
    ApplicationModel --> ActiveModel
    ActiveModel --> ActiveModelName
    ActiveModel --> Validate
    ActiveModel --> Dirty
    ActiveModel --> Conversion
    CallbackValidation --> Validate
    CallbackValidation --> Callbacks
    ApplicationModel --> ActiveModelSerializer
    ApplicationModel --> SecurePassword
```

`ActiveModel` mewajibkan `ActiveModelName`, `Validate`, `Dirty`, dan `Conversion`. `ValidateWithCallbacks` menggabungkan `Validate` dengan `Callbacks`. `ActiveModelSerializer` dapat dipakai oleh tipe yang mengimplementasikan Serde `Serialize`; ia bukan supertrait `ActiveModel`. `SecurePassword` adalah helper state password opsional yang dimiliki/digunakan model aplikasi.

### Urutan lifecycle callback validation

```mermaid
flowchart TD
    BeforeValidation --> NormalizeAttributes
    NormalizeAttributes --> ValidateContext
    ValidateContext --> AfterValidation
    NormalizeAttributes --> NormalizationErrors
    NormalizationErrors --> AfterValidation
```

Normalisasi error ditambahkan ke koleksi sebagai error `base` dengan kind `normalization`; hook `after_validation` tetap berjalan.

### Serialization dan terjemahan validasi

```mermaid
flowchart TD
    ValidationRule --> ValidationCatalog
    ValidationCatalog --> LocalizedMessage
    ActiveModelSerializer --> SerializationOptions
    ActiveModelSerializer --> ExtendedSerializationOptions
    ActiveModelSerializer --> NestedSerializationOptions
    SerializationOptions --> SerializedOutput
    ExtendedSerializationOptions --> SerializedOutput
    NestedSerializationOptions --> SerializedOutput
```

`ValidationCatalog` menyimpan pesan dan nama model/atribut per locale. Serializer menerima opsi field, nested include, dan method values untuk membentuk output JSON. Serializer XML memiliki opsi terpisah.

| Entitas | Isi atau peran |
|---|---|
| `ApplicationModel` | Struct aplikasi yang dapat mengimplementasikan `ActiveModel`, `AttributeAccess`, dan `Validate`. |
| `AttributeSet` | Menyimpan nilai saat ini/asli, nilai bertipe, definisi schema, asal nilai, dan perubahan. |
| `AttributeDefinition` | Type atribut, default, status required, dan nullable. |
| `AttributeValue` | Nilai hasil casting ke JSON, string, integer, float, boolean, date/time, decimal, atau binary. |
| `AttributeOrigin` | Asal nilai: default schema, default aplikasi, assignment, atau direct set. |
| `AttributeNormalizer` | Closure normalisasi yang terdaftar per key. |
| `AttributeTypeRegistry` | Registry caster untuk tipe atribut kustom. |
| `AttributeParameters` | Map input dengan status apakah key sudah dipermit. |
| `BelongsTo<T, K>` / `HasOne<T, K>` | Optional key typed menuju satu target model. |
| `HasMany<T, K>` | Daftar key typed untuk target model jamak. |
| `AssociationIndex<K, T>` | Lookup map in-memory yang disediakan aplikasi; wrapper association serialize foreign key, bukan target. |
| `InverseForeignKey` | Field target yang diisi oleh closure saat `HasMany::sync_inverse` dipanggil. |
| `ActiveModelApi` | Membuat model default dari map atau permitted parameters. |
| `ModelBuilder` | Assignment untuk satu instance yang akan dibangun. |
| `ModelFactory` | Baseline atribut reusable untuk membangun instance baru. |
| `ValidationSet` / `ValidationRule` | Kumpulan rule berurutan; rule dapat memakai context dan opsi. |
| `ValidationCatalog` | Pesan dan nama model/atribut yang dikelompokkan berdasarkan locale. |
| `Errors` / `ValidationError` / `NestedError` | Koleksi error, error atribut tunggal, dan error dengan path nested. |
| `AttributeAssignmentError` / `AttributeError` / `ModelBuildError` | Error parameter terlarang, schema/casting, atau validasi saat build. |
| `ActiveModelSerializer` | Trait blanket untuk tipe yang mengimplementasikan Serde `Serialize`. |
| `SerializationOptions` | Filter field top-level dengan `only` dan `except`. |
| `ExtendedSerializationOptions` / `NestedSerializationOptions` | Include nested values dan method values; nested options juga memfilter secara rekursif. |
| `SecurePassword` | State password, confirmation, challenge, digest, dan cost sebagai helper opsional. |

## Cara membaca relasi

- Satu model yang memakai `AttributeAccess` menyediakan akses ke satu `AttributeSet`. `declare_model_attributes!` dan `declare_active_model!` menghasilkan implementasi ini.
- `AttributeSet` menyimpan definisi schema dan state instance: nilai saat ini, nilai awal, nilai bertipe, asal assignment, serta perubahan. `AttributeDefinition` menyatakan type/default/constraint; `AttributeValue` menyatakan nilai hasil casting.
- `AttributeParameters` membawa map input dan status izin. Builder menerima parameter hanya setelah `permit`; `ActiveModelApi::from_parameters` juga menerima parameter yang telah diizinkan. Assignment lalu melewati schema `AttributeSet`.
- `ActiveModelBuilder<M>` mengumpulkan assignment untuk satu build. `ModelFactory<M>` menyimpan baseline dan membuat instance baru; `factory.builder()` menghasilkan builder dengan baseline tersebut.
- Validasi dapat ditulis langsung melalui `Validate` atau disusun sebagai `ValidationSet<M>` berisi beberapa `ValidationRule<M>`. Hasil validasi dikumpulkan di `Errors` sebagai `Error`.
- `AttributeAssignmentError` membedakan parameter terlarang dari error schema; `ModelBuildError` membedakan error assignment dari kumpulan error validasi. `NestedError` menambahkan path saat error dari objek anak diimpor.

## Sumber implementasi

- Atribut dan schema: [`src/attributes`](../src/attributes)
- Builder, factory, dan trait model: [`src/model`](../src/model)
- Validasi: [`src/validations`](../src/validations)
- Error: [`src/errors`](../src/errors) dan [`src/error`](../src/error)
