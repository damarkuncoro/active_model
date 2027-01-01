use active_model_rs::prelude::*;
use serde::Serialize;

#[path = "active_model_relationships/mod.rs"]
mod model_traits;

#[derive(Serialize)]
struct Address {
    city: String,
    country: String,
}

#[derive(Serialize)]
struct Account {
    id: u64,
    name: String,
    address: Address,
}

#[derive(Serialize)]
struct Directory {
    accounts: Vec<Account>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let directory = Directory {
        accounts: vec![Account {
            id: 42,
            name: String::from("Ayu"),
            address: Address {
                city: String::from("Bandung"),
                country: String::from("Indonesia"),
            },
        }],
    };

    assert_eq!(Directory::model_name().element, "directory");
    assert!(directory.is_valid());
    println!("Nested model JSON: {}", directory.as_json()?);

    let invalid_directory = Directory {
        accounts: vec![Account {
            id: 43,
            name: String::from("Raka"),
            address: Address {
                city: String::new(),
                country: String::from("Indonesia"),
            },
        }],
    };
    let errors = invalid_directory.errors();
    assert_eq!(errors.on("accounts.0.address.city").len(), 1);
    println!("Nested validation errors: {:?}", errors.full_messages());
    Ok(())
}
