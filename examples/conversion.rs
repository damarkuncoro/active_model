use active_model_rs::{ActiveModelName, Conversion, ModelName};

struct BlogPost {
    id: u64,
}

impl ActiveModelName for BlogPost {
    fn model_name() -> ModelName {
        ModelName::new("BlogPost")
    }
}

impl Conversion for BlogPost {
    fn is_persisted(&self) -> bool {
        true
    }

    fn to_key(&self) -> Option<Vec<String>> {
        Some(vec![self.id.to_string()])
    }
}

struct EmptyKey;

impl Conversion for EmptyKey {
    fn is_persisted(&self) -> bool {
        true
    }

    fn to_key(&self) -> Option<Vec<String>> {
        Some(Vec::new())
    }
}

struct NewBlogPost;

impl Conversion for NewBlogPost {
    fn to_key(&self) -> Option<Vec<String>> {
        Some(vec![String::from("42")])
    }
}

struct CompositeKey;

impl Conversion for CompositeKey {
    fn is_persisted(&self) -> bool {
        true
    }

    fn param_delimiter(&self) -> &str {
        "/"
    }

    fn to_key(&self) -> Option<Vec<String>> {
        Some(vec![String::from("team"), String::from("42")])
    }
}

fn main() {
    let post = BlogPost { id: 42 };
    let name = ModelName::new("BlogPost");

    println!("Key: {:?}", post.to_key());
    println!("Param: {:?}", post.to_param());
    println!("Partial path: {}", post.to_partial_path());
    assert_eq!(post.to_partial_path_for(&name), "blog_posts/blog_post");
    assert_eq!(post.to_param(), Some(String::from("42")));
    assert_eq!(EmptyKey.to_param(), None);
    assert_eq!(NewBlogPost.to_param(), None);
    assert_eq!(CompositeKey.to_param().as_deref(), Some("team/42"));
}
