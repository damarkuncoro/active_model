# Modul `version`

Modul ini membaca versi crate langsung dari metadata Cargo saat compile time. Nilainya mengikuti `version` di `Cargo.toml`, termasuk saat versi package berubah.

```rust
use active_model_rs::version;

assert_eq!(version::STRING, env!("CARGO_PKG_VERSION"));
println!(
    "{}.{}.{}{}",
    version::MAJOR,
    version::MINOR,
    version::TINY,
    version::PRE
);
```

`TINY` adalah komponen patch dalam semver Rust. `PRE` berisi suffix prerelease atau string kosong. Rails menyediakan `Gem::Version` dari `ActiveModel.version`; Rust menyediakan konstanta bertipe tetap.
