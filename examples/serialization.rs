use active_model_rs::{ActiveModelSerializer, SerializationOptions};
use serde::Serialize;

#[derive(Serialize)]
struct Profile {
    username: String,
    active: bool,
}

fn main() -> Result<(), serde_json::Error> {
    let profile = Profile {
        username: String::from("ayu"),
        active: true,
    };

    println!("As JSON value: {}", profile.as_json()?);
    assert_eq!(profile.serializable_hash()?, profile.as_json()?);
    let rooted = profile.as_json_with_root("profile", SerializationOptions::default())?;
    assert!(rooted.get("profile").is_some());
    assert!(profile
        .to_json_string_with_root("profile", SerializationOptions::default())?
        .contains("\"profile\""));
    println!("As JSON string: {}", profile.to_json_string()?);
    let only_username = ["username"];
    assert_eq!(
        profile.serializable_hash_with(SerializationOptions {
            only: Some(&only_username),
            except: &[],
        })?,
        profile.as_json_with(SerializationOptions {
            only: Some(&only_username),
            except: &[],
        })?
    );
    println!(
        "Selected fields: {}",
        profile.as_json_with(SerializationOptions {
            only: Some(&only_username),
            except: &[],
        })?
    );
    Ok(())
}
