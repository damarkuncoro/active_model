use super::Errors;

impl Errors {
    pub(crate) fn replace_messages_since(&mut self, start: usize, message: &str) {
        for error in self.errors.iter_mut().skip(start) {
            error.message = message
                .replace("%{attribute}", &error.attribute)
                .replace("%{kind}", &error.kind);
        }
    }
}
