use active_model_rs::{
    ActiveModelSerializer, AttributeParameters, Errors, ExtendedSerializationOptions,
    NestedSerializationOptions, SerializationOptions,
};
use serde::Serialize;
use serde_json::{json, Map, Value};

#[derive(Serialize)]
struct Address {
    city: String,
    country: String,
}

#[derive(Serialize)]
struct Account {
    name: String,
    address: Address,
}

#[derive(Serialize)]
struct Directory {
    accounts: Vec<Account>,
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let account = Account {
        name: "Ayu".into(),
        address: Address {
            city: "Bandung".into(),
            country: "Indonesia".into(),
        },
    };
    let address_only = ["city"];
    let include = [(
        "address",
        SerializationOptions {
            only: Some(&address_only),
            except: &[],
        },
    )];
    let methods = [("display_name", json!("Ayu (active)"))];
    let serialized = account.as_json_with_options(ExtendedSerializationOptions {
        fields: SerializationOptions::default(),
        include: &include,
        methods: &methods,
    })?;
    println!("{serialized}");

    let directory = Directory {
        accounts: vec![Account {
            name: "Ayu".into(),
            address: Address {
                city: "Bandung".into(),
                country: "Indonesia".into(),
            },
        }],
    };
    let city_only = ["city"];
    let account_only = ["name"];
    let address_options = NestedSerializationOptions {
        fields: SerializationOptions {
            only: Some(&city_only),
            except: &[],
        },
        include: &[],
        methods: &[],
    };
    let account_include = [("address", address_options)];
    let account_options = NestedSerializationOptions {
        fields: SerializationOptions {
            only: Some(&account_only),
            except: &[],
        },
        include: &account_include,
        methods: &[],
    };
    let directory_include = [("accounts", account_options)];
    let recursive_json = directory.as_json_with_nested_options(NestedSerializationOptions {
        fields: SerializationOptions::default(),
        include: &directory_include,
        methods: &[],
    })?;
    assert_eq!(
        directory.serializable_hash_with_nested_options(NestedSerializationOptions {
            fields: SerializationOptions::default(),
            include: &directory_include,
            methods: &[],
        })?,
        recursive_json
    );
    println!("Recursive nested JSON: {recursive_json}");

    let mut submitted = Map::<String, Value>::new();
    submitted.insert("name".into(), json!("Updated"));
    let permitted = AttributeParameters::unpermitted(submitted).permit(["name"]);
    println!("Permitted keys: {}", permitted.values().len());

    let mut child = Errors::new();
    child.add("street", "blank", "can't be blank");
    let mut parent = Errors::new();
    parent.import("address", &child);
    println!("Nested errors: {:?}", parent.full_messages());
    Ok(())
}
