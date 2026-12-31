# Studi kasus: melacak perubahan field

## Ringkasan 5W1H

| Apa | Mengapa | Siapa | Kapan | Di mana | Bagaimana |
|---|---|---|---|---|---|
| Membandingkan nilai saat ini dengan nilai awal, lalu menerapkan atau membatalkan perubahan. | Memberi model informasi perubahan sebelum layer persistence bertindak. | Implementor dan pemakai model. | Saat field diedit, disimpan, atau dipulihkan. | `dirty::AttributeTracker` dan trait `Dirty`. | Bungkus nilai dengan tracker dan implementasikan agregasi perubahan pada model. |

## Contoh satu atribut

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
- `changes_applied` menetapkan nilai saat ini sebagai nilai awal baru.
- `restore` mengembalikan nilai saat ini ke nilai awal.
- `Dirty` adalah kontrak tingkat model; implementasi model menentukan cara menggabungkan tracker beberapa field.

`AttributeTracker` melacak satu nilai. Ia tidak otomatis menemukan perubahan field di struct.
