# Studi kasus: melacak perubahan field

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Membandingkan nilai saat ini dengan nilai awal, lalu menerapkan atau membatalkan perubahan. | Memberi model informasi perubahan sebelum layer persistence bertindak. | Implementor dan pemakai model. | Saat field diedit, disimpan, atau dipulihkan. | `dirty::AttributeTracker` dan trait `Dirty`. | Bungkus nilai dengan tracker dan implementasikan agregasi perubahan pada model. |

## Contoh satu atribut

Padanan `Person` dari Rails, termasuk `changed`, `changes`, `save`, dan `previous_changes`, tersedia sebagai contoh runnable:

```bash
cargo run --example person_dirty
```

Contoh tersebut memakai `delegate_attribute_set_dirty!(Person, attributes)` sehingga implementasi model tidak perlu menulis ulang enam method delegasi `Dirty`.

```rust
use active_model_rs::AttributeTracker;

fn main() {
    let mut title = AttributeTracker::new(String::from("Draft"));
    title.set(String::from("Published"));

    assert!(title.is_changed());
    assert_eq!(title.change(), Some((&String::from("Draft"), &String::from("Published"))));

    title.restore();
    assert!(!title.is_changed());
    assert_eq!(title.get(), "Draft");
}
```

## API utama

- `new`, `get`, `original`, dan `set` mengakses nilai dan nilai awal.
- `is_changed` dan `change` membaca status perubahan.
- `get_mut` menandai nilai sebelum perubahan in-place; `set_will_change` juga tersedia untuk penandaan manual.
- `changes_applied` menetapkan nilai saat ini sebagai nilai awal baru.
- `restore` mengembalikan nilai saat ini ke nilai awal.
- `AttributeSet::changes`, `changed_values`, `attribute_was`, dan `attribute_change` menyediakan nilai perubahan per attribute.
- `AttributeSet::changes_applied` menyimpan snapshot pada `previous_changes`; `clear_changes_information` membersihkan snapshot tersebut.
- `attribute_changed_from_to` mencocokkan transisi yang belum di-commit; `attribute_previous_change` dan `attribute_previously_was` membaca transisi commit sebelumnya.
- `restore_attribute` dan `clear_attribute_change` bekerja pada satu attribute tanpa memengaruhi key lain.
- `Dirty` adalah kontrak tingkat model; implementasi model menentukan cara menggabungkan tracker beberapa field.
- Jalankan `cargo run --example errors_dirty_edge_cases` untuk melihat `attribute_was`, `attribute_change`, `changed_values`, restore, clear, dan `previous_changes`.

`AttributeTracker` melacak satu nilai. Ia tidak otomatis menemukan perubahan field di struct.
