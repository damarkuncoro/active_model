use super::Errors;

impl Errors {
    pub fn new() -> Self {
        Self { errors: Vec::new() }
    }
}
