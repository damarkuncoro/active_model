use active_model_rs::{
    ActiveModelSerializer, AttributeParameters, Errors, ExtendedSerializationOptions,
    SerializationOptions,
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
