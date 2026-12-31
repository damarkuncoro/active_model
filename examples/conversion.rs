use active_model_rs::{Conversion, ModelName};

struct BlogPost {
    id: u64,
}

impl Conversion for BlogPost {
    fn to_key(&self) -> Option<Vec<String>> {
        Some(vec![self.id.to_string()])
    }
}

fn main() {
    let post = BlogPost { id: 42 };
    let name = ModelName::new("BlogPost");

    println!("Key: {:?}", post.to_key());
    println!("Param: {:?}", post.to_param());
    println!("Partial path: {}", post.to_partial_path(&name));
}
