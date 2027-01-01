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
    ModelBuilder --> ApplicationModel
    ModelFactory --> ApplicationModel
    ModelFactory --> ModelBuilder
    ApplicationModel --> ValidationSet
    ValidationSet --> ValidationRule
    ApplicationModel --> Errors
    Errors --> ValidationError
```

Node pada diagram menunjukkan tipe atau kontrak. Panah berarti “menggunakan”, “menyimpan”, “membangun”, atau “menghasilkan”; rincian relasi ada pada tabel di bawah.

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
| `ModelBuilder` | Assignment untuk satu instance yang akan dibangun. |
| `ModelFactory` | Baseline atribut reusable untuk membangun instance baru. |
| `ValidationSet` / `ValidationRule` | Kumpulan rule berurutan; rule dapat memakai context dan opsi. |
| `Errors` / `ValidationError` | Hasil validasi model dan error per atribut. |

## Cara membaca relasi

- Satu model yang memakai `AttributeAccess` menyediakan akses ke satu `AttributeSet`. `declare_model_attributes!` dan `declare_active_model!` menghasilkan implementasi ini.
- `AttributeSet` menyimpan definisi schema dan state instance: nilai saat ini, nilai awal, nilai bertipe, asal assignment, serta perubahan. `AttributeDefinition` menyatakan type/default/constraint; `AttributeValue` menyatakan nilai hasil casting.
- `AttributeParameters` membawa map input dan status izin. Builder menerima parameter hanya setelah `permit`; assignment lalu melewati schema `AttributeSet`.
- `ActiveModelBuilder<M>` mengumpulkan assignment untuk satu build. `ModelFactory<M>` menyimpan baseline dan membuat instance baru; `factory.builder()` menghasilkan builder dengan baseline tersebut.
- Validasi dapat ditulis langsung melalui `Validate` atau disusun sebagai `ValidationSet<M>` berisi beberapa `ValidationRule<M>`. Hasil validasi dikumpulkan di `Errors` sebagai `Error`.

## Sumber implementasi

- Atribut dan schema: [`src/attributes`](../src/attributes)
- Builder, factory, dan trait model: [`src/model`](../src/model)
- Validasi: [`src/validations`](../src/validations)
- Error: [`src/errors`](../src/errors) dan [`src/error`](../src/error)
