use super::DynamicLengthOptions;

impl<M> DynamicLengthOptions<M> {
    pub fn allow_nil(mut self, allow: bool) -> Self {
        self.allow_nil = allow;
        self
    }
}
