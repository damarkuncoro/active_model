# Studi kasus: identitas dan lifecycle model

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Memberi model nama, key, status record, dan alur validasi sebelum persistence aplikasi. | Mengumpulkan kontrak model tanpa menyediakan ORM. | Implementor model dan layer aplikasi. | Saat membentuk parameter, memeriksa status record, atau menyiapkan perubahan. | `naming`, `conversion`, `dirty`, dan `model`. | Implementasikan trait dasar, lalu implementasikan `ActiveModel`. |

## Contoh trait composition

```rust
use active_model_rs::prelude::*;

struct User {
    id: Option<u64>,
}

impl ActiveModelName for User {
    fn model_name() -> ModelName {
        ModelName::new("User")
    }
}

impl Validate for User {
    fn validate(&self, _errors: &mut Errors) {}
}

impl Dirty for User {
    fn is_changed(&self) -> bool { false }
    fn changed_attributes(&self) -> Vec<String> { Vec::new() }
    fn was_changed(&self, _attribute: &str) -> bool { false }
    fn changes_applied(&mut self) {}
    fn clear_changes_information(&mut self) {}
    fn restore_attributes(&mut self) {}
}

impl Conversion for User {
    fn is_persisted(&self) -> bool {
        self.id.is_some()
    }

    fn to_key(&self) -> Option<Vec<String>> {
        self.id.map(|id| vec![id.to_string()])
    }
}

impl ActiveModel for User {}

fn main() {
    let user = User { id: Some(7) };
    assert!(user.persisted());
    assert_eq!(user.to_param(), Some(String::from("7")));
    assert_eq!(user.to_partial_path(), "users/user");
    assert_eq!(User::model_name().singular, "user");
}
```

## API utama

- `ActiveModelName::model_name` menyediakan nama model; `ModelName::with_inflections` menerima singular/plural eksplisit untuk kata tak beraturan seperti `person` / `people`. Jika singular dan plural sama, route collection mendapat suffix `_index` seperti kata uncountable di Rails. `ModelName::with_namespace("Admin::User", "Admin")` menghasilkan `param_key` `user` dan collection `admin/users`.
- `ModelName::with_namespaced_inflections` menggabungkan namespace dengan plural irregular eksplisit, misalnya `Admin::Person` menjadi collection `admin/people` dan route `people`.
- `Conversion::to_key` menentukan identitas, sedangkan `is_persisted` menentukan apakah key boleh dipakai; default `to_param` menghasilkan `None` untuk model baru atau key kosong dan memakai delimiter `-` yang dapat dioverride lewat `param_delimiter`.
- `Conversion::to_model` mengembalikan referensi ke objek yang sama, seperti `ActiveModel::Conversion#to_model`.
- `persisted` dan `is_new_record` memakai status yang sama dengan `Conversion::is_persisted`, sehingga route parameter dan lifecycle tidak bertentangan.
- `validate_and_save` memvalidasi dan memanggil `changes_applied` jika valid.

`validate_and_save` tidak menyimpan data ke database. Implementasi trait `Dirty` di contoh ini juga sengaja statis; aplikasi nyata perlu menghubungkannya dengan field yang dilacak.
