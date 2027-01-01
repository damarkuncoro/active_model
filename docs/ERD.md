# ERD konseptual `active_model_rs`

## Cakupan

Crate ini tidak menyediakan database, tabel, foreign key, atau persistence layer. Diagram berikut menggambarkan hubungan objek dan aliran data saat runtime. `Model` adalah struct milik aplikasi yang mengimplementasikan trait crate; hubungan pada diagram bukan relasi SQL.

## Diagram hubungan

```mermaid
flowchart LR
    Model["APPLICATION_MODEL<br/>ActiveModel, AttributeAccess, Validate"]
    Attributes["ATTRIBUTE_SET<br/>current and original values<br/>typed values, origins, changes"]
    Definition["ATTRIBUTE_DEFINITION<br/>type, default, required, nullable"]
    Value["ATTRIBUTE_VALUE<br/>JSON value and typed value"]
    Origin["ATTRIBUTE_ORIGIN<br/>assignment source"]
    Normalizer["ATTRIBUTE_NORMALIZER<br/>per-key normalization closure"]
    Registry["ATTRIBUTE_TYPE_REGISTRY<br/>custom type casters"]
    Parameters["ATTRIBUTE_PARAMETERS<br/>values and permitted flag"]
    Builder["MODEL_BUILDER<br/>one-build assignments"]
    Factory["MODEL_FACTORY<br/>reusable baseline attributes"]
    ValidationSet["VALIDATION_SET<br/>ordered rules"]
    Rule["VALIDATION_RULE<br/>attribute, context, options, validator"]
    Errors["ERRORS<br/>validation error collection"]
    Error["VALIDATION_ERROR<br/>attribute, kind, message, options"]

    Model -->|accesses one| Attributes
    Attributes -->|defines zero or more| Definition
    Attributes -->|stores zero or more| Value
    Attributes -->|tracks zero or more| Origin
    Attributes -->|uses per key| Normalizer
    Attributes -->|uses| Registry
    Parameters -->|permitted input| Builder
    Builder -->|collects values for| Model
    Factory -->|baseline for fresh instances| Model
    Factory -->|can start| Builder
    Model -->|may use| ValidationSet
    ValidationSet -->|contains one or more| Rule
    Model -->|validation returns| Errors
    Errors -->|contains zero or more| Error
```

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
