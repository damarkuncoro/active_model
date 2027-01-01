use active_model_rs::CallbackChain;

struct Person {
    name: String,
    created: bool,
    trace: Vec<&'static str>,
}

impl Person {
    fn create(&mut self, callbacks: &CallbackChain<Self>) -> bool {
        callbacks.run("create", self, |person| {
            person.trace.push("create action");
            person.created = true;
            true
        })
    }
}

fn main() {
    let mut callbacks = CallbackChain::default();
    callbacks.before("create", |person: &mut Person| {
        person.trace.push("before create");
        !person.name.is_empty()
    });
    callbacks.after("create", |person: &mut Person| {
        person.trace.push("after create");
    });

    let mut person = Person {
        name: "David".to_owned(),
        created: false,
        trace: Vec::new(),
    };
    assert!(person.create(&callbacks));
    assert!(person.created);
    assert_eq!(
        person.trace,
        ["before create", "create action", "after create"]
    );
    println!("created: {}", person.created);
    println!("callback order: {:?}", person.trace);
}
