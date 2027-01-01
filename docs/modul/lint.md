# Modul `lint`

`Lint::check(&model)` memeriksa kontrak Active Model dasar yang dapat diverifikasi saat runtime: metadata nama model tidak kosong, `to_model` menunjuk ke instance yang sama, hasil `is_valid` konsisten dengan `errors`, dan `is_new_record` berlawanan dengan `persisted`.

```rust
use active_model_rs::{Lint, ActiveModel};

fn check_model<M: ActiveModel>(model: &M) {
    match Lint::check(model) {
        Ok(()) => println!("model contract is valid"),
        Err(failures) => {
            for failure in failures {
                eprintln!("{}: {}", failure.check, failure.message);
            }
        }
    }
}
```

`Lint` adalah pemeriksa kontrak runtime. Ia tidak menjalankan seluruh conformance test Rails karena crate ini tidak menyediakan integrasi Action Pack/View.
