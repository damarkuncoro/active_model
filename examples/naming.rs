use active_model_rs::ModelName;

fn main() {
    let name = ModelName::new("BlogPost");
    println!("Type: {}", name.name);
    println!("Singular: {}", name.singular);
    println!("Collection: {}", name.collection);
    println!("Human: {}", name.human);
    println!("Route key: {}", name.route_key);
    let person = ModelName::with_inflections("Person", "person", "people");
    assert_eq!(person.route_key, "people");
    println!("Irregular plural route: {}", person.route_key);
}
