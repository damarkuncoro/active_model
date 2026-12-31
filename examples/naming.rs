use active_model_rs::ModelName;

fn main() {
    let name = ModelName::new("BlogPost");
    println!("Type: {}", name.name);
    println!("Singular: {}", name.singular);
    println!("Collection: {}", name.collection);
    println!("Human: {}", name.human);
    println!("Route key: {}", name.route_key);
}
