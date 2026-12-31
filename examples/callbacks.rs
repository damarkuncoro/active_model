use active_model_rs::{Callbacks, Errors};

#[derive(Default)]
struct User {
    name: String,
    callback_log: Vec<String>,
}

impl Callbacks for User {
    fn before_validation(&mut self) {
        self.callback_log.push(String::from("before validation"));
    }

    fn after_validation(&mut self, errors: &mut Errors) {
        self.callback_log
            .push(format!("after validation: {} errors", errors.len()));
    }
}

fn main() {
    let mut user = User {
        name: String::new(),
        ..Default::default()
    };

    user.before_validation();
    let mut errors = Errors::new();
    if user.name.trim().is_empty() {
        errors.add("name", "blank", "can't be blank");
    }
    user.after_validation(&mut errors);

    println!("{:?}", user.callback_log);
}
