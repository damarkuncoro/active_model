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
    println!("As JSON string: {}", profile.to_json_string()?);
    let only_username = ["username"];
    println!(
        "Selected fields: {}",
        profile.as_json_with(SerializationOptions {
            only: Some(&only_username),
            except: &[],
        })?
    );
    Ok(())
}
