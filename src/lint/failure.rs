/// One failed Active Model contract check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct LintFailure {
    pub check: &'static str,
    pub message: String,
}

impl LintFailure {
    pub fn new(check: &'static str, message: impl Into<String>) -> Self {
        Self {
            check,
            message: message.into(),
        }
    }
}
