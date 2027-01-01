# ERD konseptual `active_model_rs`

## Cakupan

Crate ini tidak menyediakan database, tabel, foreign key, atau persistence layer. Diagram berikut menggambarkan hubungan objek dan aliran data saat runtime. `Model` adalah struct milik aplikasi yang mengimplementasikan trait crate; hubungan pada diagram bukan relasi SQL.

## Diagram hubungan

```mermaid
erDiagram
    APPLICATION_MODEL ||--|| ATTRIBUTE_SET : "mengakses"
    ATTRIBUTE_SET ||--o{ ATTRIBUTE_DEFINITION : "mendefinisikan key"
    ATTRIBUTE_SET ||--o{ ATTRIBUTE_VALUE : "menyimpan nilai"
    ATTRIBUTE_SET ||--o{ ATTRIBUTE_ORIGIN : "mencatat asal nilai"
    ATTRIBUTE_SET ||--o{ ATTRIBUTE_NORMALIZER : "menormalkan per key"
    ATTRIBUTE_SET ||--|| ATTRIBUTE_TYPE_REGISTRY : "memakai"

    ATTRIBUTE_PARAMETERS }o--o{ ATTRIBUTE_VALUE : "membawa input bernama"
    MODEL_BUILDER }o--o{ ATTRIBUTE_VALUE : "mengumpulkan assignment"
    MODEL_FACTORY }o--o{ ATTRIBUTE_VALUE : "menyimpan baseline"
    MODEL_BUILDER }o--|| APPLICATION_MODEL : "membangun instance"
    MODEL_FACTORY }o--o{ APPLICATION_MODEL : "membangun instance baru"

    APPLICATION_MODEL }o--o| VALIDATION_SET : "dapat memakai"
    VALIDATION_SET ||--|{ VALIDATION_RULE : "mengelompokkan"
    APPLICATION_MODEL ||--o{ ERRORS : "menghasilkan saat validasi"
    ERRORS ||--o{ VALIDATION_ERROR : "berisi"

    APPLICATION_MODEL {
        trait ActiveModel
        trait AttributeAccess
        trait Validate
    }
    ATTRIBUTE_SET {
        map attributes
        map original_attributes
        map typed_attributes
        map definitions
        map origins
        map previous_changes
    }
    ATTRIBUTE_DEFINITION {
        AttributeType type
        JSON default
        bool required
        bool nullable
    }
    ATTRIBUTE_VALUE {
        string key
        JSON value
        AttributeValue typed_value
    }
    ATTRIBUTE_ORIGIN {
        enum origin
    }
    ATTRIBUTE_NORMALIZER {
        string key
        closure normalizer
        bool apply_to_nil
    }
    ATTRIBUTE_TYPE_REGISTRY {
        custom cast definitions
    }
    ATTRIBUTE_PARAMETERS {
        map values
        bool permitted
    }
    MODEL_BUILDER {
        map attributes
        type model
    }
    MODEL_FACTORY {
        map baseline_attributes
        type model
    }
    VALIDATION_SET {
        ordered rules
    }
    VALIDATION_RULE {
        string attribute
        list contexts
        ValidationOptions options
        validator closure
    }
    ERRORS {
        list errors
    }
    VALIDATION_ERROR {
        string attribute
        string kind
        string message
        map options
    }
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
