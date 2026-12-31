use super::ValidationCatalog;

impl ValidationCatalog {
    pub fn with_builtin_messages() -> Self {
        let mut catalog = Self::new();
        for (kind, message) in [
            ("blank", "can't be blank"),
            ("invalid", "is invalid"),
            ("inclusion", "is not included in the list"),
            ("exclusion", "is reserved"),
            ("confirmation", "doesn't match %{attribute}"),
            ("accepted", "must be accepted"),
            ("not_a_number", "is not a number"),
            ("not_an_integer", "must be an integer"),
            ("too_short", "is too short (minimum is %{count} characters)"),
            ("too_long", "is too long (maximum is %{count} characters)"),
            (
                "wrong_length",
                "is the wrong length (should be %{count} characters)",
            ),
        ] {
            catalog.insert_message("en", kind, message);
        }
        for (kind, message) in [
            ("blank", "tidak boleh kosong"),
            ("invalid", "tidak valid"),
            ("inclusion", "tidak termasuk dalam daftar yang diizinkan"),
            ("exclusion", "tidak boleh digunakan"),
            ("confirmation", "tidak cocok dengan %{attribute}"),
            ("accepted", "harus disetujui"),
            ("not_a_number", "bukan angka"),
            ("not_an_integer", "harus berupa bilangan bulat"),
            ("too_short", "terlalu pendek (minimum %{count} karakter)"),
            ("too_long", "terlalu panjang (maksimum %{count} karakter)"),
            (
                "wrong_length",
                "panjangnya tidak sesuai (harus %{count} karakter)",
            ),
        ] {
            catalog.insert_message("id", kind, message);
        }
        catalog
    }
}
