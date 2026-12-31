use super::AttributeParameters;

impl AttributeParameters {
    pub fn is_permitted(&self) -> bool {
        self.permitted
    }
}
