use active_model_rs::{
    ActiveModelXmlSerializer, NestedXmlSerializationOptions, XmlSerializationOptions,
};
use serde::Serialize;
use serde_json::json;

#[derive(Serialize)]
struct XmlProfile {
    name: String,
    active: bool,
    tags: Vec<String>,
    note: Option<String>,
    user_name: String,
}

#[derive(Serialize)]
struct Address {
    city: String,
    country: String,
}

#[derive(Serialize)]
struct Member {
    name: String,
    address: Address,
}

#[derive(Serialize)]
struct Team {
    members: Vec<Member>,
}

fn main() -> Result<(), serde_json::Error> {
    let profile = XmlProfile {
        name: "Ayu & Friends".into(),
        active: true,
        tags: vec!["rust".into(), "rails".into()],
        note: None,
        user_name: "Ayu".into(),
    };
    let only = ["name", "tags", "note"];
    let xml = profile.to_xml_with(XmlSerializationOptions {
        root: Some("profile"),
        only: Some(&only),
        except: &[],
        skip_types: false,
        dasherize: false,
    })?;
    assert!(xml.contains("Ayu &amp; Friends"));
    assert!(xml.contains("<tags type=\"array\">"));
    assert!(xml.contains("<note nil=\"true\"/>"));
    println!("{xml}");
    let without_types = profile.to_xml_with(XmlSerializationOptions {
        root: Some("profile"),
        only: Some(&only),
        except: &[],
        skip_types: true,
        dasherize: false,
    })?;
    assert!(!without_types.contains("type=\""));
    let dasherized = profile.to_xml_with(XmlSerializationOptions {
        root: Some("user_profile"),
        only: Some(&["user_name"]),
        except: &[],
        skip_types: true,
        dasherize: true,
    })?;
    assert!(dasherized.starts_with("<user-profile>"));
    assert!(dasherized.contains("<user-name>Ayu</user-name>"));

    let team = Team {
        members: vec![Member {
            name: "Ayu".into(),
            address: Address {
                city: "Bandung".into(),
                country: "Indonesia".into(),
            },
        }],
    };
    let city_only = ["city"];
    let member_only = ["name"];
    let address_options = NestedXmlSerializationOptions {
        only: Some(&city_only),
        ..Default::default()
    };
    let member_include = [("address", address_options)];
    let member_options = NestedXmlSerializationOptions {
        only: Some(&member_only),
        include: &member_include,
        methods: &[("label", json!("Ayu member"))],
        ..Default::default()
    };
    let team_include = [("members", member_options)];
    let nested_xml = team.to_xml_with_nested_options(NestedXmlSerializationOptions {
        root: Some("team"),
        include: &team_include,
        ..Default::default()
    })?;
    assert!(nested_xml.contains("<address type=\"hash\"><city>Bandung</city></address>"));
    assert!(nested_xml.contains("<label>Ayu member</label>"));
    println!("{nested_xml}");
    Ok(())
}
