use super::AttributeType;
use crate::attributes::AttributeKind;

impl AttributeType {
    pub fn kind(&self) -> Option<AttributeKind> {
        match self {
            Self::BuiltIn(kind) => Some(*kind),
            Self::Custom(_) => None,
        }
    }
}
