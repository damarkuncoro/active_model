use active_model_rs::{
    validate_with_callbacks, CallbackChain, Callbacks, Errors, Validate, VALIDATION_EVENT,
};

struct Signup {
    email: String,
    events: Vec<&'static str>,
}

impl Validate for Signup {
    fn validate(&self, errors: &mut Errors) {
        if !self.email.contains('@') {
            errors.add("email", "invalid", "is invalid");
        }
    }
}

impl Callbacks for Signup {
    fn before_validation(&mut self) {
        self.events.push("before_validation_hook");
    }

    fn after_validation(&mut self, _errors: &mut Errors) {
        self.events.push("after_validation_hook");
    }
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let mut callbacks = CallbackChain::default();
    callbacks.before(VALIDATION_EVENT, |model: &mut Signup| {
        model.events.push("chain_before");
        true
    });
    callbacks.around(VALIDATION_EVENT, |model: &mut Signup, next| {
        model.events.push("chain_around_before");
        let completed = next(model);
        model.events.push("chain_around_after");
        completed
    });
    callbacks.after(VALIDATION_EVENT, |model: &mut Signup| {
        model.events.push("chain_after");
    });

    let mut signup = Signup {
        email: "not-an-email".to_owned(),
        events: Vec::new(),
    };
    let errors = validate_with_callbacks(&mut signup, None, &callbacks)?;

    assert_eq!(errors.len(), 1);
    assert_eq!(
        signup.events,
        [
            "chain_before",
            "chain_around_before",
            "before_validation_hook",
            "after_validation_hook",
            "chain_around_after",
            "chain_after",
        ]
    );
    Ok(())
}
