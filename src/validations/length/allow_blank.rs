use super::DynamicLengthOptions;

impl<M> DynamicLengthOptions<M> {
    pub fn allow_blank(mut self, allow: bool) -> Self {
        self.allow_blank = Some(allow);
        self
    }
}
