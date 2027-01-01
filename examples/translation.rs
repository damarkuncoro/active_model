use active_model_rs::{ActiveModelName, ModelName, Translation, ValidationCatalog};

struct EmailContact;

impl ActiveModelName for EmailContact {
    fn model_name() -> ModelName {
        ModelName::new("EmailContact")
    }
}

fn main() {
    let mut catalog = ValidationCatalog::new();
    catalog.add_fallback("id-ID", "id");
    catalog.insert_model_name("id", "email_contact", "Kontak email");
    catalog.insert_model_attribute_name("id", "email_contact", "email", "Alamat email");

    assert_eq!(
        Translation::human_name::<EmailContact>("id-ID", &catalog),
        "Kontak email"
    );
    assert_eq!(
        Translation::human_attribute_name::<EmailContact>("id-ID", "email", &catalog),
        "Alamat email"
    );
    assert_eq!(Translation::i18n_scope::<EmailContact>(), "activemodel");
    assert_eq!(Translation::lookup_ancestors::<EmailContact>().len(), 1);
    println!(
        "{}",
        Translation::human_name::<EmailContact>("id-ID", &catalog)
    );
}
