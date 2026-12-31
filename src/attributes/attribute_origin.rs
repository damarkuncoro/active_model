/// Describes how the current value of an attribute entered the model.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AttributeOrigin {
    Default,
    UserProvidedDefault,
    UserAssigned,
    DirectSet,
}
